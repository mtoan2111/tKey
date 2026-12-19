# SPDX-License-Identifier: GPL-2.0-or-later
"""Build an independent IMK app. This script does not install or select it."""
from common import *
import argparse, plistlib, platform
parser = argparse.ArgumentParser()
parser.add_argument('--host-only', action='store_true')
parser.add_argument('--vni', action='store_true')
args = parser.parse_args()
mode = 'VNI' if args.vni else 'Telex'
name = 'tKey E10 ' + mode
identifier = 'vn.tkey.inputmethod.E10' + mode
app = dist / (name + '.app')
contents = app / 'Contents'
exe = contents / 'MacOS/tKeyIMK'
resources = contents / 'Resources'
exe.parent.mkdir(exist_ok=True, parents=True)
resources.mkdir(exist_ok=True)
os.environ['MACOSX_DEPLOYMENT_TARGET'] = '13.0'
run('swift','-module-cache-path',build / 'swift-cache','scripts/icon.swift')
run('iconutil','-c','icns',build / 'tKey.iconset','-o',resources / 'tKey.icns')
shutil.copyfile(build / 'tKey.iconset/icon_16x16.png', resources / 'Input.png')
for path in ('LICENSE','NOTICE.md','x-unikey-1.0.4/COPYING','x-unikey-1.0.4/AUTHORS'):
    shutil.copy(path, resources)
info = dict(CFBundleName=name, CFBundleDisplayName=name, CFBundleIdentifier=identifier,
            CFBundleExecutable=exe.name, CFBundleIconFile='tKey.icns', CFBundlePackageType='APPL',
            CFBundleShortVersionString='0.3.8', CFBundleVersion='14', NSPrincipalClass='NSApplication',
            LSMinimumSystemVersion='13.0', LSUIElement=True, NSHighResolutionCapable=True,
            InputMethodConnectionName=identifier + '_Connection',
            InputMethodServerControllerClass='TKeyController', TKeyVNI=args.vni,
            TISInputSourceID=identifier, TISIntendedLanguage='vi',
            tsInputMethodCharacterRepertoireKey=['Latn'], tsInputMethodIconFileKey='Input.png')
(contents / 'Info.plist').write_bytes(plistlib.dumps(info))
binaries = []
for arch in ([platform.machine()] if args.host_only else ['arm64','x86_64']):
    triple = ('aarch64' if arch == 'arm64' else arch) + '-apple-darwin'
    lib = build / ('libtk9-' + arch + '.a')
    run('rustc','--edition=2021','--crate-type=staticlib','-Cpanic=abort','-Copt-level=s',
        '--target',triple,'native/session.rs','-o',lib)
    source = build / ('tKeySource-' + arch + '.o')
    run('xcrun','clang','-arch',arch,'-Os','-Wall','-DTKEY_BUNDLED_TIS','-c',
        'macos/imk/source.c','-o',source)
    binary = build / ('tKeyIMK-' + arch)
    run('xcrun','clang','-arch',arch,'-Os','-fobjc-arc','-Wall','macos/imk/main.m',source,
        lib,'-framework','Cocoa','-framework','InputMethodKit','-framework','Carbon',
        '-framework','Security','-Wl,-dead_strip','-o',binary)
    binaries.append(binary)
run('lipo','-create',*binaries,'-output',exe)
run('codesign','--force','--sign',os.getenv('TKEY_SIGN_IDENTITY','-'),app)
run('codesign','--verify','--strict',app)
print(app)
