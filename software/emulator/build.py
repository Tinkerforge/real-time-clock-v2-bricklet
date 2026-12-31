#!/usr/bin/env python3

from pathlib import Path
import sys

EMULATOR_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(EMULATOR_DIR.parent / 'src' / 'bricklib2' / 'emulator'))

from virtual_bricklet import build

build(EMULATOR_DIR, 'XMC1100_Q024x0032', [
    'communication.c',
    'pcf85263a.c',
    'bricklib2/emulator/c/i2c_fifo.c',
    'bricklib2/protocols/tfp/tfp.c',
    'bricklib2/utility/communication_callback.c',
])
