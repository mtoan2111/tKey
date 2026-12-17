// Draw the tKey app mark at each native size.
import AppKit
let dir = URL(fileURLWithPath:"build/tKey.iconset",isDirectory:true)
try FileManager.default.createDirectory(at:dir,withIntermediateDirectories:true)
for size in [16,32,128,256,512] {
    for scale in [1,2] {
        let pixels = scale*size
        let canvas = NSBitmapImageRep(bitmapDataPlanes:nil,pixelsWide:pixels,pixelsHigh:pixels,
            bitsPerSample:8,samplesPerPixel:4,hasAlpha:true,isPlanar:false,colorSpaceName:.deviceRGB,
            bytesPerRow:0,bitsPerPixel:0)!
        let context = NSGraphicsContext(bitmapImageRep:canvas)!
        NSGraphicsContext.current = context
        context.cgContext.scaleBy(x:CGFloat(pixels)/1024,y:CGFloat(pixels)/1024)
        let shape = NSBezierPath(roundedRect:NSRect(x:86,y:86,width:852,height:852),xRadius:205,yRadius:205)
        NSGradient(starting:NSColor(red:0.45,green:0.075,blue:0.20,alpha:1),
                   ending:NSColor(red:0.65,green:0.16,blue:0.32,alpha:1))!.draw(in:shape,angle:48)
        NSColor(red:1,green:0.85,blue:0.90,alpha:1).setStroke()
        let mark = NSBezierPath()
        mark.lineWidth = 84
        mark.lineCapStyle = .round
        mark.lineJoinStyle = .round
        mark.move(to:NSPoint(x:368,y:697))
        mark.line(to:NSPoint(x:512,y:791))
        mark.line(to:NSPoint(x:656,y:697))
        mark.stroke()
        NSColor.white.setStroke()
        NSBezierPath(ovalIn:NSRect(x:338,y:262,width:335,height:312)).withWidth(92)
        let stem = NSBezierPath()
        stem.lineWidth = 92
        stem.lineCapStyle = .round
        stem.move(to:NSPoint(x:684,y:562))
        stem.line(to:NSPoint(x:684,y:266))
        stem.stroke()
        NSGraphicsContext.current = nil
        let name = "icon_\(size)x\(size)" + (scale == 2 ? "@2x" : "") + ".png"
        try canvas.representation(using:.png,properties:[:])!.write(to:dir.appendingPathComponent(name))
    }
}
extension NSBezierPath {
    func withWidth(_ w:CGFloat) { lineWidth=w; stroke() }
}
