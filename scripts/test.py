# SPDX-License-Identifier: GPL-2.0-or-later
from common import *
import sys
run('cargo','test','--locked')
run('cargo','build','--locked','--release','--lib')
extra = ['-fsanitize=address,undefined','-fno-sanitize-recover=all','-g'] if '--sanitize' in sys.argv else []
run('clang++','-std=c++17','-Icore','-O2',*extra,'tests/core.cpp','target/release/libtkey.a','-o','build/test-rust')
run('build/test-rust')
