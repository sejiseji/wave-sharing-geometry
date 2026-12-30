import AVFoundation
import CoreGraphics
import ImageIO
import UniformTypeIdentifiers
import Foundation
let dir = URL(fileURLWithPath: CommandLine.arguments[1])
let asset = AVURLAsset(url:dir.appendingPathComponent("ripple-direct-vs-shared.mp4"))
let generate = AVAssetImageGenerator(asset:asset)
generate.appliesPreferredTrackTransform=true
generate.requestedTimeToleranceBefore = .zero
generate.requestedTimeToleranceAfter = .zero
let out=dir.appendingPathComponent("ripple-loop.gif")
let width=640, height=320, rate=8, n=32
let dst=CGImageDestinationCreateWithURL(out as CFURL,UTType.gif.identifier as CFString,n,nil)!
CGImageDestinationSetProperties(dst,[kCGImagePropertyGIFDictionary:[kCGImagePropertyGIFLoopCount:0]] as CFDictionary)
var actual:[Double]=[]
for i in 0..<n {
  var time=CMTime.zero
  let original=try generate.copyCGImage(at:CMTime(value:Int64(i),timescale:CMTimeScale(rate)),actualTime:&time)
  actual.append(CMTimeGetSeconds(time))
  let ctx=CGContext(data:nil,width:width,height:height,bitsPerComponent:8,bytesPerRow:4*width,space:CGColorSpaceCreateDeviceRGB(),bitmapInfo:CGImageAlphaInfo.noneSkipLast.rawValue)!
  ctx.interpolationQuality = .none
  ctx.draw(original,in:CGRect(x:0,y:0,width:width,height:height))
  let scaled=ctx.makeImage()!
  // GIF centiseconds alternate 0.12s and 0.13s to preserve 4s exactly.
  let delay=(i%2==0 ? 0.12:0.13)
  CGImageDestinationAddImage(dst,scaled,[kCGImagePropertyGIFDictionary:[kCGImagePropertyGIFDelayTime:delay,kCGImagePropertyGIFUnclampedDelayTime:delay]] as CFDictionary)
}
guard CGImageDestinationFinalize(dst) else{fatalError("GIF encode")}
let source=CGImageSourceCreateWithURL(out as CFURL,nil)!
let props=CGImageSourceCopyProperties(source,nil) as! [CFString:Any]
let gif=props[kCGImagePropertyGIFDictionary] as! [CFString:Any]
guard CGImageSourceGetCount(source)==n,(gif[kCGImagePropertyGIFLoopCount] as? Int)==0 else{fatalError("GIF loop/frame count")}
var duration=0.0
for i in 0..<n {
 let frame=CGImageSourceCreateImageAtIndex(source,i,nil)!
 guard frame.width==width,frame.height==height else{fatalError("frame dimensions")}
 let p=CGImageSourceCopyPropertiesAtIndex(source,i,nil) as! [CFString:Any]
 let g=p[kCGImagePropertyGIFDictionary] as! [CFString:Any]
 duration += (g[kCGImagePropertyGIFUnclampedDelayTime] as? Double) ?? (g[kCGImagePropertyGIFDelayTime] as! Double)
 guard abs(actual[i]-Double(i)/Double(rate))<0.0001 else{fatalError("timestamp")}
}
let bytes=try out.resourceValues(forKeys:[.fileSizeKey]).fileSize!
guard abs(duration-4)<0.001,bytes<2_000_000 else{fatalError("duration/size \(duration) \(bytes)")}
print("Verified GIF: \(n) frames, \(width)x\(height), \(duration)s, 8fps sampled, repeat forever, \(bytes) bytes; actual H.264 timestamps matched.")
