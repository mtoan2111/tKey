# SPDX-License-Identifier: GPL-2.0-or-later
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import hashlib
root = Path(__file__).resolve().parent.parent
dist = root / 'dist'
dist.mkdir(exist_ok=True)
with ZipFile(dist / 'tKey-source.zip','w',ZIP_DEFLATED) as package:
    for name in ['Cargo.toml','Cargo.lock','LICENSE','README.md','NOTICE.md','.gitignore','core','macos','windows',
                 'linux','docs','scripts','tests','x-unikey-1.0.4']:
        path = root / name
        for file in sorted(path.rglob('*')) if path.is_dir() else [path]:
            if file.is_file() and file.name != '.DS_Store' and not {'__pycache__','CVS'}.intersection(file.parts) and file.suffix not in {'.pem','.p12','.pfx','.key'} and not file.name.startswith('.env'):
                package.write(file, Path('tKey') / file.relative_to(root))
with (dist / 'SHA256SUMS.txt').open('w') as checksums:
    for file in sorted(dist.glob('tKey-*.zip')):
        with ZipFile(file) as archive:
            assert archive.testzip() is None
        print(hashlib.sha256(file.read_bytes()).hexdigest(),file.name,sep='  ',file=checksums)
