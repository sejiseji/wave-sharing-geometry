import AVFoundation
import AppKit
import CoreMedia
import Foundation
let dir=URL(fileURLWithPath:CommandLine.arguments[1])
let files=(try FileManager.default.contentsOfDirectory(at:dir,includingPropertiesForKeys:[.fileSizeKey])).filter{$0.pathExtension=="mp4"}.sorted{$0.lastPathComponent<$1.lastPathComponent}
var results:[[String:Any]]=[]
for f in files {
    let asset=AVURLAsset(url:f)
    let track=asset.tracks(withMediaType:.video).first!
    let audio=asset.tracks(withMediaType:.audio).count
    let size=track.naturalSize
    let format=track.formatDescriptions.first! as! CMFormatDescription
    let subtype=CMFormatDescriptionGetMediaSubType(format)
    let codec=String(bytes:[UInt8((subtype>>24)&255),UInt8((subtype>>16)&255),UInt8((subtype>>8)&255),UInt8(subtype&255)],encoding:.ascii)!
    // Decode a source frame as the inline poster without synthetic imagery.
    let gen=AVAssetImageGenerator(asset:asset)
    gen.appliesPreferredTrackTransform=true
    gen.requestedTimeToleranceBefore = .zero
    gen.requestedTimeToleranceAfter = .zero
    let image=try gen.copyCGImage(at:CMTime(value:20,timescale:8),actualTime:nil)
    let rep=NSBitmapImageRep(cgImage:image)
    try rep.representation(using:.png,properties:[:])!.write(to:dir.appendingPathComponent(f.deletingPathExtension().lastPathComponent+".png"))
    let entry:[String:Any]=["file":f.lastPathComponent,"bytes":try f.resourceValues(forKeys:[.fileSizeKey]).fileSize!,"width":Int(size.width),"height":Int(size.height),"duration":CMTimeGetSeconds(asset.duration),"fps":track.nominalFrameRate,"audio_tracks":audio,"codec":codec,"poster_seconds":2.5]
    guard audio==0,codec=="avc1",abs(CMTimeGetSeconds(asset.duration)-4)<0.06 else {fatalError("Unexpected media metadata")}
    results.append(entry)
}
let data=try JSONSerialization.data(withJSONObject:results,options:[.prettyPrinted,.sortedKeys])
try data.write(to:dir.appendingPathComponent("metadata.json"))
print(String(data:data,encoding:.utf8)!)
