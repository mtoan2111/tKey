# SPDX-License-Identifier: GPL-2.0-or-later
"""Inspect one installed tKey IMK source, with explicit user-initiated actions."""
import argparse
from pathlib import Path
import plistlib
import subprocess
import tempfile
import time


def configure(tool, action, app, identifier):
    def call(command):
        if command == 'status':
            return subprocess.run([tool, command, identifier]).returncode
        return subprocess.run([app / 'Contents/MacOS/tKeyIMK', '--tkey-source', command]).returncode

    if action == 'status':
        return call('status')
    result = call(action)
    if result:
        return result
    # TIS may accept a request but leave the source disabled pending user
    # confirmation. Re-query from fresh processes without repeating the action.
    acceptable = {'register': {0, 3, 4, 5}, 'enable': {0, 4, 5}, 'select': {0}}
    delays = (0, 0.5, 1, 2, 4, 6, 8) if action == 'enable' else (0, 0.5, 1, 2)
    for delay in delays:
        time.sleep(delay)
        result = call('status')
        if result in acceptable[action]:
            return 0
        if result not in (2, 3, 4, 5):
            break
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('status', 'register', 'enable', 'select'))
    parser.add_argument('--vni', action='store_true')
    args = parser.parse_args()
    method = 'VNI' if args.vni else 'Telex'
    identifier = 'vn.tkey.inputmethod.E10' + method
    app = Path.home() / 'Library/Input Methods' / ('tKey E10 ' + method + '.app')
    installed = app.exists()
    if args.action != 'status' or installed:
        info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
        expected = {'CFBundleIdentifier': identifier, 'TISInputSourceID': identifier,
                    'CFBundleVersion': '13', 'CFBundleExecutable': 'tKeyIMK'}
        if app.is_symlink() or any(info.get(k) != v for k, v in expected.items()):
            raise SystemExit('Expected the installed E10 R4 bundle (build 13).')
        subprocess.run(['codesign', '--verify', '--strict', app], check=True)
        print(f"Installed IMK build 13 ({identifier}).")
    else:
        print("No local E10 R4 bundle found. TIS status alone cannot verify the build.")
    source = Path(__file__).resolve().parents[1] / 'macos/imk/source.c'
    with tempfile.TemporaryDirectory() as folder:
        tool = Path(folder) / 'source'
        subprocess.run(['xcrun', 'clang', '-Wall', '-Wextra', source, '-framework',
                        'Carbon', '-framework', 'CoreFoundation', '-o', tool], check=True)
        result = configure(tool, args.action, app, identifier)
    if result == 0 and not installed:
        print("TIS reports a selected source without a verified local bundle.")
        return 1
    if result == 3:
        print('Disabled. Add the input source in System Settings > Keyboard, then run status.')
    elif result == 5:
        print('Enabled but not selected. Select in the input menu, then run status.')
    return result


if __name__ == '__main__':
    raise SystemExit(main())
