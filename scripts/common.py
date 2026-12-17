# SPDX-License-Identifier: GPL-2.0-or-later
from pathlib import Path
import os, subprocess, shutil, json
root = Path(__file__).resolve().parent.parent
os.chdir(root)
build = root / 'build'
build.mkdir(exist_ok=True)
dist = root / 'dist'
dist.mkdir(exist_ok=True)
def run(*args):
    subprocess.run(args, check=True)
def rust(target):
    run('cargo','build','--locked','--release','--lib','--target',target)
    return str(root / 'target' / target / 'release/libtkey.a')
def notices(folder, target):
    folder.mkdir(parents=True,exist_ok=True)
    for file in ['LICENSE','NOTICE.md','x-unikey-1.0.4/COPYING','x-unikey-1.0.4/AUTHORS']:
        shutil.copy(file,folder)
    metadata = json.loads(subprocess.check_output([
        'cargo','metadata','--locked','--format-version=1','--filter-platform',target]))
    with (folder / 'ThirdParty.txt').open('w',encoding='utf8') as output:
        for dep in metadata['packages']:
            if not dep['source']:
                continue
            base = Path(dep['manifest_path']).parent
            print(dep['name'],dep['version'],dep['license'],file=output)
            for path in sorted(base.rglob('LICENSE*')):
                if path.is_file():
                    print(path.relative_to(base),path.read_text(encoding='utf8',errors='replace'),sep='\n',file=output)
