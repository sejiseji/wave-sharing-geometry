import Foundation
import AVFoundation
import CoreVideo

// Native-resolution juxtaposition only: left=actual direct frame,
// right=actual shared frame. No interpolation, inserted frames, music or effects.
let n=128, frames=96, fps: Int32=24, width=n*2,height=n, strideBytes=n*n*4
let root=FileManager.default.currentDirectoryPath
let left=try Data(contentsOf:URL(fileURLWithPath:root+"/results/direct-96.rgba"))
let right=try Data(contentsOf:URL(fileURLWithPath:root+"/results/shared-96.rgba"))
precondition(left.count==frames*strideBytes && right.count==frames*strideBytes)
let path=URL(fileURLWithPath:root+"/results/ripple-direct-vs-shared.mp4")
if FileManager.default.fileExists(atPath:path.path){try FileManager.default.removeItem(at:path)}
let writer=try AVAssetWriter(outputURL:path,fileType:.mp4)
let input=AVAssetWriterInput(mediaType:.video,outputSettings:[
    AVVideoCodecKey:AVVideoCodecType.h264,
    AVVideoWidthKey:width,
    AVVideoHeightKey:height,
    AVVideoCompressionPropertiesKey:[
        AVVideoAverageBitRateKey:3_000_000,
        AVVideoProfileLevelKey:AVVideoProfileLevelH264HighAutoLevel,
        AVVideoAllowFrameReorderingKey:false,
        AVVideoExpectedSourceFrameRateKey:Int(fps)
    ]
])
input.expectsMediaDataInRealTime=false
let adaptor=AVAssetWriterInputPixelBufferAdaptor(assetWriterInput:input,sourcePixelBufferAttributes:[
    kCVPixelBufferPixelFormatTypeKey as String:kCVPixelFormatType_32BGRA,
    kCVPixelBufferWidthKey as String:width,
    kCVPixelBufferHeightKey as String:height,
    kCVPixelBufferIOSurfacePropertiesKey as String:[:]
])
precondition(writer.canAdd(input));writer.add(input)
precondition(writer.startWriting());writer.startSession(atSourceTime:.zero)
guard let pool=adaptor.pixelBufferPool else{fatalError("pool")}
for t in 0..<frames {
    while !input.isReadyForMoreMediaData {
        precondition(writer.status == .writing)
        Thread.sleep(forTimeInterval:0.001)
    }
    var pb:CVPixelBuffer?
    precondition(CVPixelBufferPoolCreatePixelBuffer(kCFAllocatorDefault,pool,&pb)==kCVReturnSuccess)
    let p=pb!
    precondition(CVPixelBufferLockBaseAddress(p,[])==kCVReturnSuccess)
    let base=CVPixelBufferGetBaseAddress(p)!.bindMemory(to:UInt8.self,capacity:CVPixelBufferGetBytesPerRow(p)*height)
    let row=CVPixelBufferGetBytesPerRow(p)
    left.withUnsafeBytes{la in right.withUnsafeBytes{ra in
        let l=la.bindMemory(to:UInt8.self),r=ra.bindMemory(to:UInt8.self)
        for y in 0..<height{for x in 0..<width{
            let src=t*strideBytes+(y*n+x%n)*4,off=y*row+x*4
            let s=x<n ? l:r
            base[off]=s[src+2];base[off+1]=s[src+1];base[off+2]=s[src];base[off+3]=255
        }}
    }}
    CVPixelBufferUnlockBaseAddress(p,[])
    precondition(adaptor.append(p,withPresentationTime:CMTime(value:Int64(t),timescale:fps)))
}
input.markAsFinished()
writer.endSession(atSourceTime:CMTime(value:Int64(frames),timescale:fps))
let wait=DispatchSemaphore(value:0);writer.finishWriting{wait.signal()};wait.wait()
precondition(writer.status == .completed,"writer \(String(describing:writer.error))")

// Verify actual playback samples via AVAssetReader, not just writer status.
// The MP4 is lossy and numerical proof remains the raw GPU/PNG comparison.
let asset=AVURLAsset(url:path)
let tracks=asset.tracks(withMediaType:.video),audio=asset.tracks(withMediaType:.audio)
precondition(tracks.count==1&&audio.isEmpty)
let track=tracks[0]
precondition(Int(abs(track.naturalSize.width))==width&&Int(abs(track.naturalSize.height))==height)
let reader=try AVAssetReader(asset:asset)
let output=AVAssetReaderTrackOutput(track:track,outputSettings:[kCVPixelBufferPixelFormatTypeKey as String:kCVPixelFormatType_32BGRA])
precondition(reader.canAdd(output));reader.add(output);precondition(reader.startReading())
var t=0,total=0,maxc=0
while let sample=output.copyNextSampleBuffer(){
    let stamp=CMSampleBufferGetPresentationTimeStamp(sample)
    precondition(abs(stamp.seconds-Double(t)/Double(fps))<1e-6 && t<frames)
    guard let p=CMSampleBufferGetImageBuffer(sample)else{fatalError("decode")}
    CVPixelBufferLockBaseAddress(p,.readOnly)
    let row=CVPixelBufferGetBytesPerRow(p)
    let decoded=CVPixelBufferGetBaseAddress(p)!.bindMemory(to:UInt8.self,capacity:row*height)
    left.withUnsafeBytes{la in right.withUnsafeBytes{ra in
        let l=la.bindMemory(to:UInt8.self),r=ra.bindMemory(to:UInt8.self)
        for y in 0..<height{for x in 0..<width{
            let src=t*strideBytes+(y*n+x%n)*4,off=y*row+x*4
            let s=x<n ? l:r
            for k in 0..<3{let e=abs(Int(decoded[off+k])-Int(s[src+2-k]));total+=e;maxc=max(maxc,e)}
        }}
    }}
    CVPixelBufferUnlockBaseAddress(p,.readOnly);t+=1
}
precondition(reader.status == .completed&&t==frames)
precondition(abs(asset.duration.seconds-Double(frames)/Double(fps))<0.05)
let mae=Double(total)/Double(t*width*height*3)
precondition(mae<8,"video perceptual encoding error unexpectedly high")
print("MP4 decoded: \(width)x\(height), videoFrames=\(t), duration=\(asset.duration.seconds)s, fps=\(fps), audioTracks=\(audio.count), decodedRGB_MAE=\(mae), maxChannel=\(maxc)")
