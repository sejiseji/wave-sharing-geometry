import Foundation
import Metal
import CoreGraphics
import ImageIO
import UniformTypeIdentifiers
import simd

struct Params {
    var dims: SIMD4<UInt32>
    var flags: SIMD4<Int32>
    var style: SIMD4<Float>
}
struct Event {
    var x: UInt32
    var y: UInt32
    var t: UInt32
    var gain: Float
}
struct Key: Equatable {
    let n:Int
    let h:Int
    let coeff:Float
    let brush:Int
    let boundary:Int // -1 means uniform periodic (only accepted)
}
struct Cache {
    let key:Key
    let buffer:MTLBuffer
    let gpu:Double
    let wall:Double
}
struct Packed {
    let key:Key
    let buffer:MTLBuffer
    let meta:MTLBuffer
    let entries:[SIMD4<UInt32>]
    let gpu:Double
    let wall:Double
}
struct Output {
    let rgba:MTLBuffer
    let history:MTLBuffer?
    let frames:Int
    let gpu:Double
    let wall:Double
}

let N=128,H=96
let key=Key(n:N,h:H,coeff:0.125,brush:1,boundary:-1)
precondition(MemoryLayout<Event>.stride==16 && MemoryLayout<Params>.stride==48)

func now()->UInt64{DispatchTime.now().uptimeNanoseconds}
func ms(_ t:UInt64)->Double{Double(now()-t)/1.0e6}
func gpuMs(_ b:MTLCommandBuffer)->Double{(b.gpuEndTime-b.gpuStartTime)*1000.0}
guard let device=MTLCreateSystemDefaultDevice(),let queue=device.makeCommandQueue() else {fatalError("Metal GPU unavailable")}
let root=FileManager.default.currentDirectoryPath
let source=try String(contentsOfFile:root+"/ripple.metal",encoding:.utf8)
let opts=MTLCompileOptions()
opts.fastMathEnabled=false
let lib=try device.makeLibrary(source:source,options:opts)
let advance=try device.makeComputePipelineState(function:lib.makeFunction(name:"advance")!)
let compose=try device.makeComputePipelineState(function:lib.makeFunction(name:"compose")!)
let packPipe=try device.makeComputePipelineState(function:lib.makeFunction(name:"pack_support")!)
let compactPipe=try device.makeComputePipelineState(function:lib.makeFunction(name:"compose_support")!)
let fusedPipe=try device.makeComputePipelineState(function:lib.makeFunction(name:"fused_support")!)
let shade=try device.makeComputePipelineState(function:lib.makeFunction(name:"shade")!)
let group=MTLSize(width:16,height:8,depth:1)
let grid=MTLSize(width:N,height:N,depth:1)
let cells=N*N
func buf(_ count:Int)->MTLBuffer{guard let a=device.makeBuffer(length:count,options:.storageModeShared)else{fatalError("allocation \(count)")};return a}
func clear(_ b:MTLBuffer){memset(b.contents(),0,b.length)}
func setEvents(_ enc:MTLComputeCommandEncoder,_ events:[Event],_ index:Int){
    if events.isEmpty {
        var q=Event(x:0,y:0,t:0,gain:0)
        enc.setBytes(&q,length:MemoryLayout<Event>.stride,index:index)
    } else {
        events.withUnsafeBytes{enc.setBytes($0.baseAddress!,length:$0.count,index:index)}
    }
}
func p(_ t:Int,_ slot:Int,_ count:Int,_ wall:Int,_ image:Int,_ record:Bool)->Params{
    Params(dims:SIMD4(UInt32(N),UInt32(t),UInt32(slot),UInt32(count)),
           flags:SIMD4(Int32(wall),Int32(image),record ? 1:0,31),
           style:SIMD4(key.coeff,4.5,0,0))
}
func finish(_ cmd:MTLCommandBuffer,_ enc:MTLComputeCommandEncoder,_ start:UInt64)->(Double,Double){
    enc.endEncoding();cmd.commit();cmd.waitUntilCompleted()
    guard cmd.status == .completed else{fatalError("Metal command failed: \(String(describing:cmd.error))")}
    let gm=gpuMs(cmd)
    precondition(gm>0,"GPU timing unavailable")
    return(gm,ms(start))
}
func encodeShade(_ enc:MTLComputeCommandEncoder,_ u:MTLBuffer,_ rgba:MTLBuffer,_ t:Int,_ image:Int){
    enc.setComputePipelineState(shade);enc.setBuffer(u,offset:0,index:0);enc.setBuffer(rgba,offset:0,index:1)
    var pp=p(t,0,0,-1,image,false);enc.setBytes(&pp,length:MemoryLayout<Params>.stride,index:2)
    enc.dispatchThreads(grid,threadsPerThreadgroup:group)
    enc.memoryBarrier(scope:.buffers)
}
func checkEvents(_ es:[Event],_ target:Int){
    precondition(target>=0 && target<H && es.count<=64)
    precondition(es.allSatisfy{Int($0.x)<N&&Int($0.y)<N&&Int($0.t)<H&&$0.gain.isFinite})
}
// Cache generation: real GPU step solver with one compact brush at origin.
// Timing includes command buffer/encoder, buffer allocations, initialization,
// every compute step, optional history write (all cache ages), and completion.
func buildCache()->Cache{
    let start=now()
    var old=buf(cells*4),u=buf(cells*4),next=buf(cells*4)
    clear(old);clear(u);clear(next)
    let history=buf(H*cells*4)
    let cmd=queue.makeCommandBuffer()!,enc=cmd.makeComputeCommandEncoder()!
    let impulse=Event(x:0,y:0,t:0,gain:1)
    for t in 0..<H{
        let events=t==0 ? [impulse]:[]
        enc.setComputePipelineState(advance)
        enc.setBuffer(old,offset:0,index:0);enc.setBuffer(u,offset:0,index:1);enc.setBuffer(next,offset:0,index:2)
        enc.setBuffer(history,offset:0,index:3);setEvents(enc,events,4)
        var pp=p(t,t,events.count,-1,0,true);enc.setBytes(&pp,length:MemoryLayout<Params>.stride,index:5)
        enc.dispatchThreads(grid,threadsPerThreadgroup:group);enc.memoryBarrier(scope:.buffers)
        swap(&old,&u);swap(&u,&next)
    }
    let(g,m)=finish(cmd,enc,start)
    return Cache(key:key,buffer:history,gpu:g,wall:m)
}
func pack(_ cache:Cache)->Packed{
    precondition(cache.key==key)
    let start=now()
    var entries=[SIMD4<UInt32>]();var offset=0
    for age in 0..<H{
        let r=age+2,side=min(N,2*r+1)
        entries.append(SIMD4(UInt32(offset),UInt32(side),UInt32(r),side==N ? 1:0))
        offset+=side*side
    }
    let metadata=entries.withUnsafeBytes{b in device.makeBuffer(bytes:b.baseAddress!,length:b.count,options:.storageModeShared)!}
    let packed=buf(offset*4)
    let cmd=queue.makeCommandBuffer()!,enc=cmd.makeComputeCommandEncoder()!
    enc.setComputePipelineState(packPipe)
    enc.setBuffer(cache.buffer,offset:0,index:0);enc.setBuffer(packed,offset:0,index:1);enc.setBuffer(metadata,offset:0,index:2)
    var wh=SIMD2(UInt32(N),UInt32(H));enc.setBytes(&wh,length:MemoryLayout.size(ofValue:wh),index:3)
    enc.dispatchThreads(MTLSize(width:N,height:N,depth:H),threadsPerThreadgroup:group)
    let(g,m)=finish(cmd,enc,start)
    return Packed(key:key,buffer:packed,meta:metadata,entries:entries,gpu:g,wall:m)
}
func auditPack(_ cache:Cache,_ packed:Packed)->Int{
    let base=cache.buffer.contents().bindMemory(to:Float.self,capacity:H*cells)
    let small=packed.buffer.contents().bindMemory(to:Float.self,capacity:packed.buffer.length/4)
    var omitted=0,verified=0
    for (age,m) in packed.entries.enumerated(){
        let r=Int(m.z),side=Int(m.y),offset=Int(m.x)
        for y in 0..<N{for x in 0..<N{
            let v=base[age*cells+y*N+x]
            let sx=x>=N/2 ? x-N:x,sy=y>=N/2 ? y-N:y
            if m.w==0 && (abs(sx)>r||abs(sy)>r){
                precondition(v==0,"nonzero omitted")
                omitted+=1
            } else {
                let idx=m.w != 0 ? offset+y*N+x:offset+(sy+r)*side+(sx+r)
                precondition(v.bitPattern==small[idx].bitPattern,"pack changed retained value")
                verified+=1
            }
        }}
    }
    precondition(omitted+verified==H*cells)
    return omitted
}
func direct(_ es:[Event],_ target:Int,_ full:Bool,_ audit:Bool,_ wall:Int = -1)->Output {
    checkEvents(es,target)
    let start=now()
    var old=buf(cells*4),u=buf(cells*4),next=buf(cells*4)
    clear(old);clear(u);clear(next)
    let frames=full ? target+1:1
    let rgba=buf(frames*cells*4)
    let history=audit ? buf(frames*cells*4):nil
    let dummy=buf(4)
    let cmd=queue.makeCommandBuffer()!,enc=cmd.makeComputeCommandEncoder()!
    for t in 0...target{
        let events=es.filter{Int($0.t)==t}
        let show=full || t==target
        let image=full ? t:0
        enc.setComputePipelineState(advance)
        enc.setBuffer(old,offset:0,index:0);enc.setBuffer(u,offset:0,index:1);enc.setBuffer(next,offset:0,index:2)
        enc.setBuffer(history ?? dummy,offset:0,index:3);setEvents(enc,events,4)
        var pp=p(t,image,events.count,wall,image,audit&&show)
        enc.setBytes(&pp,length:MemoryLayout<Params>.stride,index:5)
        enc.dispatchThreads(grid,threadsPerThreadgroup:group);enc.memoryBarrier(scope:.buffers)
        if show{encodeShade(enc,next,rgba,t,image)}
        swap(&old,&u);swap(&u,&next)
    }
    let(g,m)=finish(cmd,enc,start)
    return Output(rgba:rgba,history:history,frames:frames,gpu:g,wall:m)
}
func shared(_ cache:Cache,_ es:[Event],_ target:Int,_ full:Bool,_ audit:Bool,_ requested:Key = key)->Output?{
    // Strict cache contract: changed wall, coefficient, brush, grid or horizon rejected.
    guard cache.key==requested,requested.boundary == -1 else{return nil}
    checkEvents(es,target)
    let start=now()
    let cur=buf(cells*4),frames=full ? target+1:1
    let rgba=buf(frames*cells*4),history=audit ? buf(frames*cells*4):nil,dummy=buf(4)
    let cmd=queue.makeCommandBuffer()!,enc=cmd.makeComputeCommandEncoder()!
    let times=full ? Array(0...target):[target]
    for (image,t) in times.enumerated(){
        let events=es.filter{Int($0.t)<=t}
        enc.setComputePipelineState(compose)
        enc.setBuffer(cache.buffer,offset:0,index:0);enc.setBuffer(cur,offset:0,index:1)
        enc.setBuffer(history ?? dummy,offset:0,index:2);setEvents(enc,events,3)
        var pp=p(t,image,events.count,-1,image,audit)
        enc.setBytes(&pp,length:MemoryLayout<Params>.stride,index:4)
        enc.dispatchThreads(grid,threadsPerThreadgroup:group);enc.memoryBarrier(scope:.buffers)
        encodeShade(enc,cur,rgba,t,image)
    }
    let(g,m)=finish(cmd,enc,start)
    return Output(rgba:rgba,history:history,frames:frames,gpu:g,wall:m)
}
func compact(_ cache:Packed,_ es:[Event],_ target:Int,_ full:Bool,_ audit:Bool,_ requested:Key=key)->Output?{
    guard cache.key==requested,requested.boundary == -1 else{return nil}
    checkEvents(es,target)
    let start=now()
    let cur=buf(cells*4),frames=full ? target+1:1
    let rgba=buf(frames*cells*4),history=audit ? buf(frames*cells*4):nil,dummy=buf(4)
    let cmd=queue.makeCommandBuffer()!,enc=cmd.makeComputeCommandEncoder()!
    let times=full ? Array(0...target):[target]
    for (image,t) in times.enumerated(){
        let events=es.filter{Int($0.t)<=t}
        enc.setComputePipelineState(compactPipe)
        enc.setBuffer(cache.buffer,offset:0,index:0);enc.setBuffer(cur,offset:0,index:1)
        enc.setBuffer(history ?? dummy,offset:0,index:2);setEvents(enc,events,3)
        var pp=p(t,image,events.count,-1,image,audit)
        enc.setBytes(&pp,length:MemoryLayout<Params>.stride,index:4)
        enc.setBuffer(cache.meta,offset:0,index:5)
        enc.dispatchThreads(grid,threadsPerThreadgroup:group);enc.memoryBarrier(scope:.buffers)
        encodeShade(enc,cur,rgba,t,image)
    }
    let(g,m)=finish(cmd,enc,start)
    return Output(rgba:rgba,history:history,frames:frames,gpu:g,wall:m)
}
func fused(_ cache:Packed,_ es:[Event],_ target:Int,_ full:Bool,_ audit:Bool,_ requested:Key=key)->Output?{
    guard cache.key==requested,requested.boundary == -1 else{return nil}
    checkEvents(es,target)
    let start=now()
    let frames=full ? target+1:1
    let rgba=buf(frames*cells*4),history=audit ? buf(frames*cells*4):nil,dummy=buf(4)
    let cmd=queue.makeCommandBuffer()!,enc=cmd.makeComputeCommandEncoder()!
    let times=full ? Array(0...target):[target]
    for (image,t) in times.enumerated(){
        let events=es.filter{Int($0.t)<=t}
        enc.setComputePipelineState(fusedPipe)
        enc.setBuffer(cache.buffer,offset:0,index:0);enc.setBuffer(rgba,offset:0,index:1)
        enc.setBuffer(history ?? dummy,offset:0,index:2);setEvents(enc,events,3)
        var pp=p(t,image,events.count,-1,image,audit)
        enc.setBytes(&pp,length:MemoryLayout<Params>.stride,index:4)
        enc.setBuffer(cache.meta,offset:0,index:5)
        enc.dispatchThreads(grid,threadsPerThreadgroup:group)
        // Each dispatch writes a distinct output frame; no height dependency
        // and no intermediate field/second shade dispatch.
    }
    let(g,m)=finish(cmd,enc,start)
    return Output(rgba:rgba,history:history,frames:frames,gpu:g,wall:m)
}
func events(_ count:Int,_ variant:Int)->[Event]{
    (0..<count).map{i in
        let x=24+(i*29+variant*11)%80,y=24+(i*17+variant*7)%80
        let delay=(i*7+variant*3)%32
        let gain=(0.14+0.025*Float((i+variant)%7)) * ((i+variant)%5==0 ? -1:1)
        return Event(x:UInt32(x),y:UInt32(y),t:UInt32(delay),gain:gain)
    }
}
let visualEvents=[
    Event(x:34,y:44,t:0,gain:0.38),
    Event(x:89,y:78,t:10,gain:0.34),
    Event(x:58,y:85,t:24,gain:0.32),
    Event(x:94,y:34,t:36,gain:0.28)
]
func compare(_ a:Output,_ b:Output)->(Double,Double,Int,Int,Double) {
    precondition(a.frames==b.frames)
    let count=a.frames*cells
    let x=a.history!.contents().bindMemory(to:Float.self,capacity:count)
    let y=b.history!.contents().bindMemory(to:Float.self,capacity:count)
    var maxh:Double=0,sum:Double=0
    for i in 0..<count{
        let e=abs(Double(x[i])-Double(y[i]))
        precondition(e.isFinite);maxh=max(maxh,e);sum+=e*e
    }
    let xa=a.rgba.contents().bindMemory(to:UInt8.self,capacity:count*4)
    let xb=b.rgba.contents().bindMemory(to:UInt8.self,capacity:count*4)
    var changed=0,maxc=0,total=0
    for i in 0..<count{
        var diff=false
        for k in 0..<3{let e=abs(Int(xa[4*i+k])-Int(xb[4*i+k]));if e>0{diff=true};maxc=max(maxc,e);total+=e}
        if diff{changed+=1}
    }
    return(maxh,sqrt(sum/Double(count)),changed,maxc,Double(total)/Double(count*3))
}
func pixelBytes(_ b:MTLBuffer,_ frame:Int)->[UInt8]{
    let base=b.contents().advanced(by:frame*cells*4).bindMemory(to:UInt8.self,capacity:cells*4)
    return Array(UnsafeBufferPointer(start:base,count:cells*4))
}
func png(_ pixels:[UInt8],_ width:Int,_ height:Int,_ path:String,_ scale:Int=1){
    var out=[UInt8](repeating:255,count:width*height*scale*scale*4)
    let w=width*scale,h=height*scale
    for y in 0..<h{for x in 0..<w{let s=((y/scale)*width+x/scale)*4,d=(y*w+x)*4
        out[d]=pixels[s];out[d+1]=pixels[s+1];out[d+2]=pixels[s+2]
    }}
    let prov=CGDataProvider(data:Data(out) as CFData)!
    let image=CGImage(width:w,height:h,bitsPerComponent:8,bitsPerPixel:32,bytesPerRow:w*4,space:CGColorSpace(name:CGColorSpace.sRGB)!,bitmapInfo:CGBitmapInfo(rawValue:CGImageAlphaInfo.noneSkipLast.rawValue),provider:prov,decode:nil,shouldInterpolate:false,intent:.defaultIntent)!
    let url=URL(fileURLWithPath:path),dest=CGImageDestinationCreateWithURL(url as CFURL,UTType.png.identifier as CFString,1,nil)!
    CGImageDestinationAddImage(dest,image,nil);precondition(CGImageDestinationFinalize(dest))
}
func exportImages(_ a:Output,_ b:Output){
    // Exact raw GPU shade output, all 96 frames. No interpolation. Kept so
    // the standalone video writer uses only actual rendered frames.
    precondition(a.frames==H && b.frames==H)
    try! Data(bytes:a.rgba.contents(),count:a.frames*cells*4).write(to:URL(fileURLWithPath:root+"/results/direct-96.rgba"))
    try! Data(bytes:b.rgba.contents(),count:b.frames*cells*4).write(to:URL(fileURLWithPath:root+"/results/shared-96.rgba"))

    let times=[16,32,56,80]
    let width=N*3,height=N*times.count
    var sheet=[UInt8](repeating:255,count:width*height*4)
    for (j,t) in times.enumerated(){
        let x=pixelBytes(a.rgba,t),y=pixelBytes(b.rgba,t)
        for yy in 0..<N{for xx in 0..<N{let s=(yy*N+xx)*4
            for k in 0..<3{
                sheet[((j*N+yy)*width+xx)*4+k]=x[s+k]
                sheet[((j*N+yy)*width+N+xx)*4+k]=y[s+k]
                sheet[((j*N+yy)*width+2*N+xx)*4+k]=UInt8(min(255,16*abs(Int(x[s+k])-Int(y[s+k]))))
            }
        }}
    }
    png(sheet,width,height,root+"/results/ripple-comparison.png",2)
    for t in stride(from:0,to:H,by:6) {
        let u=pixelBytes(b.rgba,t)
        png(u,N,N,root+String(format:"/results/frames/shared-%03d.png",t),3)
    }
}

print("device=\(device.name), Metal compute + offscreen RGBA8 shade; grid=\(N)x\(N) H=\(H), key=uniform-periodic, fastMath=false")
let initial=buildCache()
let initialCompact=pack(initial)
let omitted=auditPack(initial,initialCompact)
print("PACK,exact_zero_omitted=\(omitted),full_B=\(initial.buffer.length),packed_B=\(initialCompact.buffer.length),meta_B=\(initialCompact.meta.length)")
let warmA=direct(visualEvents,30,false,true)
let warmB=shared(initial,visualEvents,30,false,true)!
print("warmup compare \(compare(warmA,warmB))")
let auditCases:[(String,[Event])]=[("one",events(1,1)),("eight",events(8,2)),("thirtytwo",events(32,3)),("visual",visualEvents)]
for (name,es) in auditCases {
    let a=direct(es,H-1,true,true)
    let b=shared(initial,es,H-1,true,true)!
    let packed=compact(initialCompact,es,H-1,true,true)!
    let ee=compare(b,packed)
    precondition(ee.0==0 && ee.2==0,"packed changed full-cache outputs")
    let f=fused(initialCompact,es,H-1,true,true)!
    let ef=compare(b,f)
    precondition(ef.0==0 && ef.2==0,"fused changed full-cache outputs")
    let e=compare(a,b)
    // Numeric tolerance, visual diff measured not concealed.
    precondition(e.0<1e-4 && e.2<cells*H/100 && e.3<10,"unexpected visual differences")
    print("AUDIT,\(name),packed_vs_full_zero=true,fused_vs_full_zero=true,height_max=\(e.0),height_rms=\(e.1),pixels_changed=\(e.2)/\(cells*H),max_channel=\(e.3),mean_channel=\(e.4)")
    if name=="visual"{exportImages(a,b)}
}
// Negative changed boundary. Unsupported contract is rejected; an intentional
// comparison against uniform reconstruction demonstrates why recomputation is needed.
let invalid=Key(n:N,h:H,coeff:key.coeff,brush:key.brush,boundary:N/2)
let nearWall=[Event(x:58,y:64,t:0,gain:0.4)]
precondition(shared(initial,nearWall,50,false,true,invalid)==nil && compact(initialCompact,nearWall,50,false,true,invalid)==nil && fused(initialCompact,nearWall,50,false,true,invalid)==nil)
let wallResult=direct(nearWall,50,false,true,N/2)
let uniformResult=shared(initial,nearWall,50,false,true)!
let eWall=compare(wallResult,uniformResult)
precondition(eWall.0>0.005)
print("NEGATIVE,changed_wall,gate=rejected,height_max=\(eWall.0),pixels_changed=\(eWall.2)/\(cells)")

// Actual timed comparison, rendering same number of frames in each method.
// Different scenarios deliberately change positions/delays/amplitude to avoid
// treating a pre-existing whole solved sequence as free in either baseline.
struct TimingCase{let label:String;let count:Int;let full:Bool;let targets:[Int]}
let cases=[
    TimingCase(label:"seq1",count:1,full:true,targets:[95,95,95]),
    TimingCase(label:"seq8",count:8,full:true,targets:[95,95,95]),
    TimingCase(label:"seq32",count:32,full:true,targets:[95,95,95]),
    TimingCase(label:"seek4",count:4,full:false,targets:[18,77,42,93,29,81,55,88]),
    TimingCase(label:"seek32",count:32,full:false,targets:[18,77,42,93,29,81,55,88])
]
print("case,rep,events,shots,rendered_frames,prep_gpu_ms,prep_wall_ms,pack_gpu_ms,pack_wall_ms,direct_gpu_ms,direct_wall_ms,shared_gpu_ms,shared_wall_ms,compact_gpu_ms,compact_wall_ms,fused_gpu_ms,fused_wall_ms,shared_including_prep_gpu_ms,shared_including_prep_wall_ms,compact_including_prep_gpu_ms,compact_including_prep_wall_ms,fused_including_prep_gpu_ms,fused_including_prep_wall_ms,full_cache_B,compact_cache_with_meta_B")
for rep in 0..<4{
    let K=buildCache(),KP=pack(K)
    for test in cases{
        var directGpu=0.0,directWall=0.0,sharedGpu=0.0,sharedWall=0.0,compactGpu=0.0,compactWall=0.0,fusedGpu=0.0,fusedWall=0.0
        for (i,target) in test.targets.enumerated(){
            let e=events(test.count,i+1)
            var a:Output?,b:Output?,c:Output?,d:Output?
            for order in 0..<4{
                switch (order+rep)%4{
                case 0:a=direct(e,target,test.full,false)
                case 1:b=shared(K,e,target,test.full,false)!
                case 2:c=compact(KP,e,target,test.full,false)!
                default:d=fused(KP,e,target,test.full,false)!
                }
            }
            let da=a!,sb=b!,cp=c!,fu=d!
            directGpu+=da.gpu;directWall+=da.wall;sharedGpu+=sb.gpu;sharedWall+=sb.wall;compactGpu+=cp.gpu;compactWall+=cp.wall;fusedGpu+=fu.gpu;fusedWall+=fu.wall
            let n=da.frames*cells,pa=da.rgba.contents().bindMemory(to:UInt8.self,capacity:n*4),pb=sb.rgba.contents().bindMemory(to:UInt8.self,capacity:n*4),pc=cp.rgba.contents().bindMemory(to:UInt8.self,capacity:n*4),pd=fu.rgba.contents().bindMemory(to:UInt8.self,capacity:n*4)
            var diff=0,maxc=0
            for j in 0..<n{
                var ch=false
                for k in 0..<3{let e=abs(Int(pa[j*4+k])-Int(pb[j*4+k]));maxc=max(maxc,e);if e>0{ch=true};precondition(pb[j*4+k]==pc[j*4+k]&&pb[j*4+k]==pd[j*4+k])}
                if ch{diff+=1}
            }
            precondition(diff<n/100+1 && maxc<10)
        }
        let frames=test.full ? test.targets.reduce(0){$0+$1+1}:test.targets.count
        print("\(test.label),\(rep),\(test.count),\(test.targets.count),\(frames),\(K.gpu),\(K.wall),\(KP.gpu),\(KP.wall),\(directGpu),\(directWall),\(sharedGpu),\(sharedWall),\(compactGpu),\(compactWall),\(fusedGpu),\(fusedWall),\(K.gpu+sharedGpu),\(K.wall+sharedWall),\(K.gpu+KP.gpu+compactGpu),\(K.wall+KP.wall+compactWall),\(K.gpu+KP.gpu+fusedGpu),\(K.wall+KP.wall+fusedWall),\(K.buffer.length),\(KP.buffer.length+KP.meta.length)")
    }
}
