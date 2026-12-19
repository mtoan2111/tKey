# SPDX-License-Identifier: GPL-2.0-or-later
"""Compile the TSF DLL. Does not register or activate an input profile."""
from common import *
import argparse, re, sys
parser = argparse.ArgumentParser()
parser.add_argument('--arch', choices=['x64','x86','arm64'], default='x64')
parser.add_argument('--vni', action='store_true')
args = parser.parse_args()
mode = 'VNI' if args.vni else 'Telex'
folder = dist / ('TSF-' + args.arch)
folder.mkdir(exist_ok=True)
dll = folder / ('tKeyE10' + mode + '.dll')
msvc = sys.platform == 'win32'
triple = {'x64':'x86_64','x86':'i686','arm64':'aarch64'}[args.arch]
platform = 'msvc' if msvc else ('gnullvm' if args.arch == 'arm64' else 'gnu')
target = triple + '-pc-windows-' + platform
archive = build / ('tk9-' + target + ('.lib' if msvc else '.a'))
if msvc:
    if not shutil.which('cl.exe') or not os.getenv('LIB'):
        where = Path(os.environ['ProgramFiles(x86)']) / 'Microsoft Visual Studio/Installer/vswhere.exe'
        vs = subprocess.check_output([where,'-latest','-products','*','-requires',
            'Microsoft.VisualStudio.Component.VC.Tools.x86.x64','-property','installationPath',
            '-utf8'],encoding='utf8').strip()
        if not vs:
            raise SystemExit('Install Visual Studio Build Tools with Desktop development with C++.')
        setup = Path(vs) / 'VC/Auxiliary/Build/vcvarsall.bat'
        arch = {'x64':'x64','x86':'x64_x86','arm64':'x64_arm64'}[args.arch]
        env = subprocess.check_output(f'call "{setup}" {arch} >nul && set',shell=True, text=True, errors='replace')
        for line in env.splitlines():
            key, _, val = line.partition('=')
            if key.upper() in {'PATH','LIB','LIBPATH','INCLUDE'}:
                os.environ[key] = val
    if os.path.isfile('build/rust/bin/rustc.exe'):
        os.environ['PATH'] = str(build/'rust/bin') + os.pathsep + os.environ['PATH']
run('rustc','--edition=2021','--crate-type=staticlib','-Cpanic=abort','-Copt-level=s','-Clto=fat',
    *(['-Ctarget-feature=+crt-static'] if msvc else []),
    '--target',target,'native/session.rs','-o',archive)
source = 'windows/tsf/Service.cpp'
exports = 'windows/tsf/service.def'
resource = build / ('tsf-' + args.arch + '-' + mode + '.res')
if msvc:
    run('rc.exe','/nologo','/iwindows','/fo'+str(resource),'windows/tsf/service.rc')
    run('cl.exe','/nologo','/std:c++17','/EHsc','/O2','/MT','/LD','/W4',
        *(['/DTKEY_VNI'] if args.vni else []),source,'/Fo'+str(build/'tsf.obj'),resource,archive,
        '/link','/DEPENDENTLOADFLAG:0x800','/OPT:REF','/DEF:'+exports,'/OUT:'+str(dll),'/IMPLIB:'+str(build/'tsf.lib'),
        'user32.lib','ole32.lib','oleaut32.lib','uuid.lib','advapi32.lib',
        'ntdll.lib','ws2_32.lib','bcrypt.lib','userenv.lib','synchronization.lib',
        'kernel32.lib','dbghelp.lib','legacy_stdio_definitions.lib')
else:
    zig = os.getenv('ZIG','zig')
    os.environ.setdefault('ZIG_GLOBAL_CACHE_DIR',str(build/'zig-cache'))
    run(zig,'rc','/iwindows','windows/tsf/service.rc',resource)
    nm = ['xcrun','nm'] if sys.platform=='darwin' else ['llvm-nm']
    symbols = subprocess.check_output([*nm,'-A',archive],stderr=subprocess.DEVNULL,text=True)
    probes = re.findall(r'(compiler_builtins-[^():\s]+\.o)[):]+.* T (?:_{2,3}chkstk(?:_ms)?|__alloca)$',symbols,re.M)
    if probes:
        run(zig,'ar','d',archive,*probes)
    args_link = [zig,'c++','-target',('x86' if args.arch=='x86' else triple)+'-windows-gnu',
        '-std=c++17','-Wall','-Wextra','-Os','-s','-fno-rtti','-fno-exceptions','-shared','-Wl,--gc-sections',
        *(['-DTKEY_VNI'] if args.vni else []),source,exports,resource,archive,'-ladvapi32','-lole32',
        '-loleaut32','-luuid','-luser32','-lws2_32','-luserenv','-lntdll','-lbcrypt',
        '-lapi-ms-win-core-synch-l1-2-0']
    # Zig's MinGW unwind archive requests DLL exports even with an explicit
    # .def. Link a private copy without those directives ahead of the runtime.
    # Discover the archive selected for this target, not another cached build.
    probe = build / ('tsf-' + args.arch + '-' + mode + '-probe.dll')
    result = subprocess.run([*args_link,'-v','-o',probe],text=True,stderr=subprocess.PIPE)
    if result.returncode:
        raise SystemExit(result.stderr)
    cache = Path(os.environ['ZIG_GLOBAL_CACHE_DIR']).resolve()
    matched = re.search(re.escape(str(cache)) + r'/o/([0-9a-f]+)/unwind\.lib\b',result.stderr)
    if not matched:
        raise SystemExit('Cannot locate the Zig 0.13 MinGW unwind archive.')
    original = cache / 'o' / matched[1] / 'unwind.lib'
    private = build / ('tsf-' + args.arch + '-' + mode + '-unwind.lib')
    objcopy = shutil.which('llvm-objcopy')
    if not objcopy and shutil.which(nm[-1]):
        adjacent = Path(shutil.which(nm[-1])).resolve().with_name('llvm-objcopy')
        if adjacent.is_file():
            objcopy = adjacent
    if not objcopy:
        host = re.search(r'^host: (.+)$',subprocess.check_output(['rustc','-vV'],text=True),re.M)[1]
        sysroot = subprocess.check_output(['rustc','--print','sysroot'],text=True).strip()
        objcopy = Path(sysroot) / 'lib/rustlib' / host / 'bin/llvm-objcopy'
        if not objcopy.exists():
            raise SystemExit('Install llvm-objcopy or rustup component add llvm-tools-preview.')
    run(objcopy,'--remove-section=.drectve',original,private)
    run(*args_link,private,'-o',dll)
    probe.unlink()

def verify(path):
    """Check the linked DLL before it is handed out: architecture, exactly the
    exports in service.def, the dependent DLL search restriction and size."""
    import struct
    data = Path(path).read_bytes()
    def fail(message):
        raise SystemExit(f'{path}: {message}')
    if len(data) > 2 * 1024 * 1024:
        fail(f'unexpected size {len(data)} bytes')
    if data[:2] != b'MZ':
        fail('not a PE file')
    pe = struct.unpack_from('<I', data, 0x3c)[0]
    if data[pe:pe + 4] != b'PE\0\0':
        fail('missing PE signature')
    machine, sections, _, _, _, optional_size, characteristics = struct.unpack_from('<HHIIIHH', data, pe + 4)
    expected = {'x64': 0x8664, 'x86': 0x14c, 'arm64': 0xaa64}[args.arch]
    if machine != expected:
        fail(f'machine 0x{machine:x}, expected 0x{expected:x}')
    if not characteristics & 0x2000:
        fail('not a DLL')
    optional = pe + 24
    plus = struct.unpack_from('<H', data, optional)[0] == 0x20b
    directories = optional + (112 if plus else 96)
    table = []
    for i in range(sections):
        name, vsize, va, rsize, raw = struct.unpack_from('<8sIIII', data, optional + optional_size + i * 40)
        table.append((va, max(vsize, rsize), raw))
    def offset(rva):
        for va, size, raw in table:
            if va <= rva < va + size:
                return raw + rva - va
        fail(f'RVA 0x{rva:x} outside sections')
    def cstring(rva):
        start = offset(rva)
        return data[start:data.index(b'\0', start)].decode('ascii')
    export_rva, export_size = struct.unpack_from('<II', data, directories)
    if not export_rva:
        fail('no export table')
    export = offset(export_rva)
    functions, names, _, name_table = struct.unpack_from('<IIII', data, export + 20)
    exported = {cstring(struct.unpack_from('<I', data, offset(name_table) + 4 * i)[0]) for i in range(names)}
    declared = set(re.findall(r'^\s+(\w+)', Path(exports).read_text(), re.M))
    if exported != declared or functions != len(declared):
        fail(f'exports {sorted(exported)} ({functions} functions), expected {sorted(declared)}')
    load_rva, load_size = struct.unpack_from('<II', data, directories + 8 * 10)
    if not load_rva:
        fail('no load configuration, DependentLoadFlags missing')
    config = offset(load_rva)
    field = 0x4e if plus else 0x36
    if struct.unpack_from('<I', data, config)[0] < field + 2:
        fail('load configuration too small for DependentLoadFlags')
    flags = struct.unpack_from('<H', data, config + field)[0]
    if flags & 0x800 == 0:
        fail(f'DependentLoadFlags 0x{flags:x} does not restrict to System32')

verify(dll)
for path in ('LICENSE','NOTICE.md','x-unikey-1.0.4/COPYING','x-unikey-1.0.4/AUTHORS'):
    shutil.copy(path,folder)
print(dll)
