# SPDX-License-Identifier: GPL-2.0-or-later
from common import *
import json, plistlib
metadata = json.loads(subprocess.check_output([
    'cargo', 'metadata', '--locked', '--format-version=1', '--no-deps']))
version = next(p['version'] for p in metadata['packages'] if p['name'] == 'tkey')
app = dist / 'tKey.app'
contents = app / 'Contents'
exe = contents / 'MacOS/tKey'
exe.parent.mkdir(exist_ok=True,parents=True)
resources = contents / 'Resources'
os.environ['MACOSX_DEPLOYMENT_TARGET']='13.0'
notices(resources / 'Licenses','aarch64-apple-darwin')
cache = str(build / 'swift-cache')
run('swift','-module-cache-path',cache,'scripts/icon.swift')
from icons import icons
icons(resources)
with (contents / 'Info.plist').open('wb') as f:
    plistlib.dump(dict(CFBundleExecutable='tKey', CFBundleIdentifier='vn.tkey.input',
        CFBundleName='tKey', CFBundleIconFile='tKey', CFBundlePackageType='APPL',
        CFBundleShortVersionString=version,CFBundleVersion='28',LSMinimumSystemVersion='13.0',
        LSUIElement=True,NSHighResolutionCapable=True,NSPrincipalClass='NSApplication',
        NSHumanReadableCopyright='tKey • X-UniKey © Phạm Kim Long • GPL v2+'),f)
binaries = []
for arch in ['arm64','x86_64']:
    target = arch+'-apple-macosx13.0'
    core = rust(('aarch64' if arch=='arm64' else arch)+'-apple-darwin')
    binary = str(build / ('tKey-'+arch))
    run('swiftc','-O','-target',target,'-module-cache-path',cache,'-import-objc-header',
        'core/tkey.h','macos/main.swift','macos/Input.swift','macos/Traits.swift','macos/Panel.swift','macos/Updater.swift',core,'-Xlinker','-dead_strip','-o',binary)
    binaries.append(binary)
run('lipo','-create',*binaries,'-output',str(exe))
run('codesign','--force','--sign',os.environ.get('TKEY_SIGN_IDENTITY','-'),str(app))
run('codesign','--verify','--deep','--strict',str(app))
run('ditto','-c','-k','--keepParent',str(app),str(dist / 'tKey-macOS.zip'))
