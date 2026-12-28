import Foundation
import AVFoundation
import CoreVideo

// Read-only audit of the already encoded movie. No writer, no GPU capture.
let root=URL(fileURLWithPath:FileManager.default.currentDirectoryPath).deletingLastPathComponent().appendingPathComponent("shader-wave/results")
let video=root.appendingPathComponent("ripple-direct-vs-shared.mp4")
let raw=[try Data(contentsOf:root.appendingPathComponent("direct-96.rgba")),try Data(contentsOf:root.appendingPathComponent("shared-96.rgba"))]
let n=128,w=256,h=128,fps=24,nf=96
let size=n*n*4
precondition(raw.allSatisfy{$0.count==size*nf})
let av=AVURLAsset(url:video)
let tracks=av.tracks(withMediaType:.video)
precondition(tracks.count==1 && av.tracks(withMediaType:.audio).isEmpty)
let tr=tracks[0]
precondition(Int(abs(tr.naturalSize.width))==w && Int(abs(tr.naturalSize.height))==h)
let rd=try AVAssetReader(asset:av)
let ro=AVAssetReaderTrackOutput(track:tr,outputSettings:[kCVPixelBufferPixelFormatTypeKey as String:kCVPixelFormatType_32BGRA])
precondition(rd.canAdd(ro));rd.add(ro);precondition(rd.startReading())
var t=0, sum=[Int64](repeating:0,count:2), mx=[Int](repeating:0,count:2)
var maxFrameMAE=0.0
while let sample=ro.copyNextSampleBuffer(){
    precondition(t<nf)
    let pts=CMSampleBufferGetPresentationTimeStamp(sample).seconds
    precondition(abs(pts-Double(t)/Double(fps))<1e-6)
    guard let image=CMSampleBufferGetImageBuffer(sample) else{fatalError("missing frame")}
    precondition(CVPixelBufferGetWidth(image)==w && CVPixelBufferGetHeight(image)==h)
    precondition(CVPixelBufferLockBaseAddress(image,.readOnly)==kCVReturnSuccess)
    let row=CVPixelBufferGetBytesPerRow(image)
    guard let base=CVPixelBufferGetBaseAddress(image) else{fatalError("no decoded base")}
    let b=base.assumingMemoryBound(to:UInt8.self)
    var frameSum:Int64=0
    for k in 0..<2{
        raw[k].withUnsafeBytes{ bytes in
            let ref=bytes.bindMemory(to:UInt8.self)
            for y in 0..<n{
                for x in 0..<n{
                    let j=y*row+(k*n+x)*4, p=t*size+(y*n+x)*4
                    for c in 0..<3{
                        let e=abs(Int(b[j+c])-Int(ref[p+2-c]))
                        sum[k]+=Int64(e);frameSum+=Int64(e);mx[k]=max(mx[k],e)
                    }
                }
            }
        }
    }
    CVPixelBufferUnlockBaseAddress(image,.readOnly)
    maxFrameMAE=max(maxFrameMAE,Double(frameSum)/Double(w*h*3))
    t+=1
}
precondition(rd.status == .completed && t==nf)
precondition(abs(av.duration.seconds-4.0)<0.05)
let sideDen=Double(n*n*3*nf)
let ma=Double(sum[0])/sideDen,mb=Double(sum[1])/sideDen
precondition((ma+mb)/2<8)
print("Read-only decoded frames: \(t), duration \(av.duration.seconds)s, PTS grid 24fps, audio tracks 0")
print("Left source RGB MAE \(ma), right source RGB MAE \(mb), combined \((ma+mb)/2), maxchannels \(mx), worst-frame-MAE \(maxFrameMAE)")
