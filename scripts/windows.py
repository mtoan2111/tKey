# SPDX-License-Identifier: GPL-2.0-or-later
from common import *
import json, re, sys

folder = dist / 'Windows'
folder.mkdir(exist_ok=True)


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

    run('rc.exe', '/nologo', '/iwindows', '/fobuild/tKey.res', 'windows/tKey.rc')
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
        'ws2_32.lib', 'dbghelp.lib', 'synchronization.lib', 'comdlg32.lib', 'bcrypt.lib', '/defaultlib:libcmt')


def cross_compile():
    os.environ.setdefault('ZIG_GLOBAL_CACHE_DIR',str(build / 'zig-cache'))
    zig = os.environ.get('ZIG','zig')
    run(zig,'rc','/iwindows','windows/tKey.rc','build/tKey.res')
    # ring uses the target's C compiler and archiver.
    for tool,command in [('CC','cc -target x86_64-windows-gnu'), ('AR','ar')]:
        wrapper = build / ('zig-' + tool.lower())
        wrapper.write_text(f"#!{sys.executable}\nimport os,sys\n"
            f"os.execvp({zig!r}, [{zig!r}, *{command.split()!r}, "
            "*[arg for arg in sys.argv[1:] if arg != '--target=x86_64-pc-windows-gnu']])\n")
        wrapper.chmod(0o755)
        os.environ[tool + '_x86_64_pc_windows_gnu'] = str(wrapper)
    archive=rust('x86_64-pc-windows-gnu')
    # Zig supplies its own stack probe. Exclude only the duplicate Rust object
    # from the temporary link archive, preserving the original Cargo output.
    nm = ['xcrun','nm'] if sys.platform=='darwin' else ['llvm-nm']
    symbols=subprocess.check_output([*nm,'-A',archive],stderr=subprocess.DEVNULL,text=True)
    probes=re.findall(r'(compiler_builtins-[^():\s]+\.o)[):]+.* T ___chkstk_ms$',symbols,re.M)
    if probes:
        archive=shutil.copyfile(archive,build / 'win-link.a')
        run(zig,'ar','d',archive,*probes)
    run(zig,'cc','-target','x86_64-windows-gnu','-Os',archive,'build/tKey.res',
        '-Wl,--subsystem,windows','-s','-luser32','-lshell32','-lgdi32','-lole32','-loleaut32','-lcomdlg32',
        '-lpropsys','-lapi-ms-win-core-winrt-error-l1-1-0','-lunwind','-ladvapi32','-lws2_32','-luserenv','-lntdll','-lbcrypt','-lkernel32','-o',str(build / 'tKey.exe'))


if sys.platform == 'win32':
    msvc()
else:
    cross_compile()

shutil.copy2(build / 'tKey.exe',folder / 'tKey.exe')
notices(folder / 'Licenses', 'x86_64-pc-windows-msvc' if sys.platform=='win32' else 'x86_64-pc-windows-gnu')
shutil.copy('windows/Microsoft-MIT.txt',folder / 'Licenses')
from zipfile import ZipFile, ZIP_DEFLATED
with ZipFile(dist / 'tKey-Windows-x64.zip','w',ZIP_DEFLATED) as package:
    for file in [folder / 'tKey.exe', *(folder / 'Licenses').glob('*')]:
        package.write(file, Path('tKey') / file.relative_to(folder))
