# SPDX-License-Identifier: GPL-2.0-or-later
# Builds the IBus engine into build/linux. Needs cargo, a C compiler,
# pkg-config and libibus-1.0-dev.
from common import *
import re
out = Path(os.environ.get('TKEY_OUT', build / 'linux'))
out.mkdir(parents=True, exist_ok=True)
run('cargo','build','--locked','--release','--lib')
target = Path(os.environ.get('CARGO_TARGET_DIR', root / 'target'))
flags = subprocess.check_output(['pkg-config','--cflags','--libs','ibus-1.0'], text=True).split()
binary = out / 'ibus-engine-tkey'
run(os.environ.get('CC','cc'),'-std=c11','-O2','-Wall','-Wextra','-Icore','linux/engine.c',
    str(target / 'release/libtkey.a'),*flags,'-lpthread','-ldl','-lm','-o',str(binary))
version = re.search(r'^version = "(.+)"', (root / 'Cargo.toml').read_text(), re.M).group(1)
component = (root / 'linux/tkey.xml.in').read_text(encoding='utf8')
(out / 'tkey.xml').write_text(component.replace('@EXEC@',str(binary)).replace('@VERSION@',version), encoding='utf8')
print(binary)
