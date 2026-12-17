from pathlib import Path
from struct import pack

def icons(resources):
    folder = Path('build/tKey.iconset')
    raw = b''
    sizes = [16,32,128,256,512]
    for scale, codes in [('', ['icp4','icp5','ic07','ic08','ic09']),
                         ('@2x',['ic11','ic12','ic13','ic14','ic10'])]:
        for size, code in zip(sizes,codes):
            chunk = (folder / f'icon_{size}x{size}{scale}.png').read_bytes()
            raw += pack('>4sI',code.encode(),8+len(chunk)) + chunk
    (resources / 'tKey.icns').write_bytes(pack('>4sI',b'icns',8+len(raw))+raw)
    sizes = sizes[:-1]
    table = pack('<HHH',0,1,len(sizes))
    raw = b''
    for size in sizes:
        image = (folder / f'icon_{size}x{size}.png').read_bytes()
        table += pack('<BBBBHHII',size%256,size%256,0,0,1,32,len(image),6+len(sizes)*16+len(raw))
        raw += image
    Path('windows/tKey.ico').write_bytes(table+raw)
