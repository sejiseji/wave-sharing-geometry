import Foundation
import AVFoundation
import CoreVideo
import CoreMedia
import Dispatch
let w=64,h=48,frames=96,fps:Int32=24
let root=URL(fileURLWithPath:"results",isDirectory:true)
func encode(_ raw:Data,_ path:URL,_ bitrate:Int) throws {
    if FileManager.default.fileExists(atPath:path.path){try FileManager.default.removeItem(at:path)}
    let writer=try AVAssetWriter(outputURL:path,fileType:.mp4)
    let settings:[String:Any]=[AVVideoCodecKey:AVVideoCodecType.h264,AVVideoWidthKey:w,AVVideoHeightKey:h,AVVideoCompressionPropertiesKey:[AVVideoAverageBitRateKey:bitrate,AVVideoMaxKeyFrameIntervalKey:24,AVVideoExpectedSourceFrameRateKey:24,AVVideoAllowFrameReorderingKey:false]]
    let input=AVAssetWriterInput(mediaType:.video,outputSettings:settings)
    input.expectsMediaDataInRealTime=false
    let attrs:[String:Any]=[kCVPixelBufferPixelFormatTypeKey as String:kCVPixelFormatType_32BGRA,kCVPixelBufferWidthKey as String:w,kCVPixelBufferHeightKey as String:h]
    let adaptor=AVAssetWriterInputPixelBufferAdaptor(assetWriterInput:input,sourcePixelBufferAttributes:attrs)
    guard writer.canAdd(input) else {fatalError("writer can't add video input")};writer.add(input)
    guard writer.startWriting() else {fatalError("writer start \(String(describing: writer.error))")};writer.startSession(atSourceTime:.zero)
    let pixels=Array(raw);precondition(pixels.count==w*h*frames)
    for t in 0..<frames {
        var waits=0
        while !input.isReadyForMoreMediaData {Thread.sleep(forTimeInterval:0.002);waits+=1;if writer.status == .failed || waits>5000 {fatalError("writer timeout \(String(describing:writer.error))")}}
        guard let pool=adaptor.pixelBufferPool else {fatalError("no pool")};var pb:CVPixelBuffer?
        guard CVPixelBufferPoolCreatePixelBuffer(kCFAllocatorDefault,pool,&pb)==kCVReturnSuccess,let b=pb else {fatalError("buffer failure")}
        CVPixelBufferLockBaseAddress(b,[]);let p=CVPixelBufferGetBaseAddress(b)!.assumingMemoryBound(to:UInt8.self);let stride=CVPixelBufferGetBytesPerRow(b)
        for y in 0..<h{for x in 0..<w{let v=pixels[t*w*h+y*w+x];let j=y*stride+4*x;p[j]=v;p[j+1]=v;p[j+2]=v;p[j+3]=255}}
        CVPixelBufferUnlockBaseAddress(b,[])
        guard adaptor.append(b,withPresentationTime:CMTime(value:Int64(t),timescale:fps)) else {fatalError("append \(String(describing:writer.error))")}
    }
    writer.endSession(atSourceTime:CMTime(value:Int64(frames),timescale:fps));input.markAsFinished();let sem=DispatchSemaphore(value:0);writer.finishWriting{sem.signal()};precondition(sem.wait(timeout:.now()+20) == .success);guard writer.status == .completed else {fatalError("writer finish \(String(describing:writer.error))")}
}
func decode(_ path:URL) throws -> (Data,Int){let asset=AVURLAsset(url:path);let tracks=asset.tracks(withMediaType:.video);precondition(tracks.count==1);let reader=try AVAssetReader(asset:asset);let output=AVAssetReaderTrackOutput(track:tracks[0],outputSettings:[kCVPixelBufferPixelFormatTypeKey as String:kCVPixelFormatType_32BGRA]);reader.add(output);precondition(reader.startReading());var result=Data();var spread=0;var t=0
 while let sample=output.copyNextSampleBuffer(){let ts=CMSampleBufferGetPresentationTimeStamp(sample).seconds;precondition(abs(ts-Double(t)/Double(fps))<1e-4);guard let b=CMSampleBufferGetImageBuffer(sample) else {fatalError("missing buffer")};precondition(CVPixelBufferGetWidth(b)==w&&CVPixelBufferGetHeight(b)==h);CVPixelBufferLockBaseAddress(b,.readOnly);let p=CVPixelBufferGetBaseAddress(b)!.assumingMemoryBound(to:UInt8.self);let stride=CVPixelBufferGetBytesPerRow(b);var a=[UInt8]();a.reserveCapacity(w*h);for y in 0..<h{for x in 0..<w{let j=y*stride+4*x;let rgb=[Int(p[j]),Int(p[j+1]),Int(p[j+2])];spread=max(spread,rgb.max()!-rgb.min()!);a.append(UInt8((rgb.reduce(0,+)+1)/3))}};CVPixelBufferUnlockBaseAddress(b,.readOnly);result.append(contentsOf:a);t+=1}
 precondition(reader.status == .completed&&t==frames&&result.count==frames*w*h);return(result,spread)
}
print("clip,target_bps,file_bytes,decoded_frames,max_rgb_spread,encode_ms,decode_ms,mismatched_gray_pixels,max_abs_gray_error,mse,psnr_db")
for name in ["reference","overlay"]{let raw=try Data(contentsOf:root.appendingPathComponent(name+".gray"));for bitrate in [64000,256000]{let base="\(name)-h264-\(bitrate)";let path=root.appendingPathComponent(base+".mp4");let t=Date();try encode(raw,path,bitrate);let enc=Date().timeIntervalSince(t)*1000;let q=Date();let (reconstructed,spread)=try decode(path);let dec=Date().timeIntervalSince(q)*1000;try reconstructed.write(to:root.appendingPathComponent(base+".gray"));let diffs=zip(raw,reconstructed).map{abs(Int($0)-Int($1))};let mse=Double(diffs.map{$0*$0}.reduce(0,+))/Double(diffs.count);let psnr=mse==0 ? "inf":String(10*log10(255*255/mse));let len=(try FileManager.default.attributesOfItem(atPath:path.path)[.size] as! NSNumber).intValue;print("\(name),\(bitrate),\(len),\(frames),\(spread),\(enc),\(dec),\(diffs.filter{$0>0}.count),\(diffs.max()!),\(mse),\(psnr)")}}
