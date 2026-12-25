# SPDX-License-Identifier: GPL-2.0-or-later
# Builds the IBus engine into build/linux, and with "deb" a package into dist.
# Needs cargo, a C compiler, pkg-config and libibus-1.0-dev. Build the package on
# the oldest Ubuntu it is meant for: newer ones run it, older ones do not.
from common import *
import gzip, re, sys
out = Path(os.environ.get('TKEY_OUT', build / 'linux'))
out.mkdir(parents=True, exist_ok=True)
run('cargo','build','--locked','--release','--lib')
target = Path(os.environ.get('CARGO_TARGET_DIR', root / 'target'))
flags = subprocess.check_output(['pkg-config','--cflags','--libs','ibus-1.0'], text=True).split()
binary = out / 'ibus-engine-tkey'
run(os.environ.get('CC','cc'),'-std=gnu11','-O2','-Wall','-Wextra','-Icore','linux/engine.c',
    str(target / 'release/libtkey.a'),*flags,'-lpthread','-ldl','-lm','-Wl,--gc-sections','-s','-o',str(binary))
version = os.environ.get('TKEY_VERSION') or re.search(r'^version = "(.+)"', (root / 'Cargo.toml').read_text(), re.M).group(1)
component = (root / 'linux/tkey.xml.in').read_text(encoding='utf8')
def describe(path, program):
    path.write_text(component.replace('@EXEC@',program).replace('@VERSION@',version), encoding='utf8')
describe(out / 'tkey.xml', str(binary))
print(binary)
if 'deb' in sys.argv[1:]:
    def query(*args):
        return subprocess.check_output(args, text=True).strip()
    arch = query('dpkg','--print-architecture')
    libc = max((tuple(map(int, v.split('.'))) for v in
        re.findall(r'GLIBC_([0-9.]+)', query('objdump','-T',str(binary)))))
    tree = out / 'deb'
    if tree.exists():
        shutil.rmtree(tree)
    program = tree / 'usr/libexec/ibus-engine-tkey'
    program.parent.mkdir(parents=True)
    shutil.copy(binary, program)
    describe_to = tree / 'usr/share/ibus/component/tkey.xml'
    describe_to.parent.mkdir(parents=True)
    describe(describe_to, '/usr/libexec/ibus-engine-tkey')
    doc = tree / 'usr/share/doc/tkey'
    notices(doc / 'licenses', query('rustc','-vV').split('host: ')[1].split()[0])
    shutil.copy('linux/README.md', doc)
    (doc / 'copyright').write_text('tKey, https://github.com/mtoan2111/tKey\nLicense: GPL-2.0-or-later\n\n'
        'On Debian systems the full text is in /usr/share/common-licenses/GPL-2.\n'
        'Notices of tKey and of the libraries it contains are in /usr/share/doc/tkey/licenses.\n', encoding='utf8')
    with gzip.GzipFile(doc / 'changelog.gz', 'wb', 9, mtime=0) as log:
        log.write(f'tkey ({version}) stable; urgency=medium\n\n  * See https://github.com/mtoan2111/tKey/releases\n'.encode())
    size = sum(p.stat().st_size for p in tree.rglob('*') if p.is_file()) // 1024 + 1
    control = tree / 'DEBIAN/control'
    control.parent.mkdir()
    control.write_text(f'''Package: tkey
Version: {version}
Architecture: {arch}
Maintainer: tKey <mtoan2111@users.noreply.github.com>
Installed-Size: {size}
Depends: ibus (>= 1.5.22), libibus-1.0-5 (>= 1.5.22), libglib2.0-0 (>= 2.64), libgcc-s1, libc6 (>= {'.'.join(map(str, libc))})
Section: utils
Priority: optional
Homepage: https://github.com/mtoan2111/tKey
Description: Vietnamese input for IBus without an underline
 tKey types Vietnamese with Telex or VNI. Letters go straight into the
 application, so nothing is underlined while a word is being typed.
''', encoding='utf8')
    for path in [tree, *tree.rglob('*')]:
        path.chmod(0o755 if path.is_dir() or path == program else 0o644)
    package = Path(os.environ.get('TKEY_OUT', dist)) / f'tkey_{version}_{arch}.deb'
    run('dpkg-deb','--root-owner-group','-Zxz','--build',str(tree),str(package))
    print(package)
