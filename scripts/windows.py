# SPDX-License-Identifier: GPL-2.0-or-later
from common import *
import json, re, sys

arch = os.getenv('TKEY_ARCH','x64')
target, zig_target = {
    'x64': ('x86_64-pc-windows-gnu','x86_64-windows-gnu'),
    'x86': ('i686-pc-windows-gnu','x86-windows-gnu'),
    'arm64': ('aarch64-pc-windows-gnullvm','aarch64-windows-gnu')
}[arch]
if sys.platform=='win32' and arch!='x64':
    raise SystemExit('Use the Zig cross-build for x86 and ARM64.')
folder = dist / ('Windows' if arch=='x64' else 'Windows-'+arch)
folder.mkdir(exist_ok=True)


def version_header():
    # Generate both the numeric and display versions from the Cargo manifest.
    version = json.loads(subprocess.check_output(
        ['cargo', 'metadata', '--locked', '--no-deps', '--format-version=1']))['packages'][0]['version']
    parts = version.split('-')[0].split('+')[0].split('.')
    if len(parts) != 3 or any(not n.isdecimal() or int(n) > 65535 for n in parts):
        raise ValueError(f'Invalid Windows version: {version}')
    (build / 'tkey-version.h').write_text(
        '#define TKEY_VERSION ' + ','.join(parts + ['0']) + '\n'
        f'#define TKEY_VERSION_TEXT "{version}"\n', encoding='ascii')


def msvc():
    target = 'x86_64-pc-windows-msvc'
    # Prefer the project-local toolchain when installed for offline builds.
    local = build / 'rust/bin'
    if (local / 'cargo.exe').is_file():
        os.environ['PATH'] = str(local) + os.pathsep + os.environ['PATH']
        if (build / 'cargo/config.toml').is_file():
            os.environ['CARGO_HOME'] = str(build / 'cargo')

    # Use the x64 SDK and compiler from the same VS installation.
    if not (shutil.which('cl.exe') and shutil.which('rc.exe') and os.getenv('LIB')):
        where = Path(os.environ['ProgramFiles(x86)']) / 'Microsoft Visual Studio/Installer/vswhere.exe'
        vs = subprocess.check_output([
            where, '-latest', '-products', '*', '-requires',
            'Microsoft.VisualStudio.Component.VC.Tools.x86.x64', '-property', 'installationPath',
            '-utf8'], encoding='utf8').strip()
        if not vs:
            raise SystemExit('Install Visual Studio Build Tools with Desktop development with C++.')
        setup = Path(vs) / 'VC/Auxiliary/Build/vcvars64.bat'
        env = subprocess.check_output(f'call "{setup}" >nul && set', shell=True,
                                      text=True, errors='replace')
        for line in env.splitlines():
            key, _, value = line.partition('=')
            if key.upper() in {'PATH', 'LIB', 'LIBPATH', 'INCLUDE'}:
                os.environ[key] = value

    version_header()
    run('rc.exe', '/nologo', '/iwindows', '/ibuild', '/fobuild/tKey.res', 'windows/tKey.rc')
    os.environ['RUSTFLAGS'] = (os.getenv('RUSTFLAGS', '') + ' -C target-feature=+crt-static').strip()
    run('cargo', 'build', '--locked', '--lib', '--release', '--target', target)
    metadata = json.loads(subprocess.check_output([
        'cargo', 'metadata', '--locked', '--format-version=1', '--filter-platform', target]))
    archive = Path(metadata['target_directory']) / target / 'release/tkey.lib'
    # windows-targets ships its import library in the architecture-specific crate.
    package = next(p for p in metadata['packages'] if p['name'] == 'windows_x86_64_msvc')
    imports = Path(package['manifest_path']).parent / 'lib'
    run('link.exe', '/nologo', '/machine:x64', '/subsystem:windows', '/entry:WinMainCRTStartup',
        '/manifest:no', '/opt:ref,icf', '/out:build/tKey.exe', 'build/tKey.res', archive,
        *imports.glob('windows.*.lib'), 'kernel32.lib', 'ntdll.lib', 'userenv.lib',
        'ws2_32.lib', 'dbghelp.lib', 'synchronization.lib', 'comdlg32.lib', 'bcrypt.lib', 'winmm.lib', '/defaultlib:libcmt')


def cross_compile():
    os.environ.setdefault('ZIG_GLOBAL_CACHE_DIR',str(build / 'zig-cache'))
    zig = os.environ.get('ZIG','zig')
    version_header()
    run(zig,'rc','/iwindows','/ibuild','windows/tKey.rc','build/tKey.res')
    # ring uses the target's C compiler and archiver.
    for tool,command in [('CC','cc -target '+zig_target), ('AR','ar')]:
        wrapper = build / ('zig-' + tool.lower() + ('' if arch=='x64' else '-'+arch))
        wrapper.write_text(f"#!{sys.executable}\nimport os,sys\n"
            f"os.execvp({zig!r}, [{zig!r}, *{command.split()!r}, "
            f"*[arg for arg in sys.argv[1:] if not arg.startswith('--target=')]])\n")
        wrapper.chmod(0o755)
        os.environ[tool + '_' + target.replace('-', '_')] = str(wrapper)
    archive=rust(target)
    # Zig supplies its own stack probe. Exclude only the duplicate Rust object
    # from the temporary link archive, preserving the original Cargo output.
    nm = ['xcrun','nm'] if sys.platform=='darwin' else ['llvm-nm']
    symbols=subprocess.check_output([*nm,'-A',archive],stderr=subprocess.DEVNULL,text=True)
    probes=re.findall(r'(compiler_builtins-[^():\s]+\.o)[):]+.* T (?:_{2,3}chkstk(?:_ms)?|__alloca)$',symbols,re.M)
    if probes:
        archive=shutil.copyfile(archive,build / 'win-link.a')
        run(zig,'ar','d',archive,*probes)
    run(zig,'cc','-target',zig_target,'-Os',archive,'build/tKey.res',
        '-Wl,--subsystem,windows','-s','-lwinmm','-luser32','-limm32','-lshell32','-lgdi32','-lole32','-loleaut32','-lcomdlg32',
        '-lpropsys','-ld2d1','-ldwrite','-lcomctl32','-lapi-ms-win-core-winrt-error-l1-1-0','-lapi-ms-win-core-winrt-l1-1-0','-lapi-ms-win-core-com-l1-1-0','-lunwind','-lapi-ms-win-core-synch-l1-2-0','-ladvapi32','-lws2_32','-luserenv','-lntdll','-lbcrypt','-lkernel32','-o',str(build / 'tKey.exe'))


if sys.platform == 'win32':
    msvc()
else:
    cross_compile()

shutil.copy2(build / 'tKey.exe',folder / 'tKey.exe')
notices(folder / 'Licenses', 'x86_64-pc-windows-msvc' if sys.platform=='win32' else target)
shutil.copy('windows/Microsoft-MIT.txt',folder / 'Licenses')
from zipfile import ZipFile, ZIP_DEFLATED
with ZipFile(dist / f'tKey-Windows-{arch}.zip','w',ZIP_DEFLATED) as package:
    for file in [folder / 'tKey.exe', *(folder / 'Licenses').glob('*')]:
        package.write(file, Path('tKey') / file.relative_to(folder))
