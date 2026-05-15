#!/usr/bin/env bash

set -euo pipefail

MODELS=(T2T1 T3W1 T2B1 T3B1 D001 D002 T3T1)

for model in "${MODELS[@]}"; do
    xtask build firmware -m ${model} --bootloader-devel
    xtask build boardloader -m ${model} --bootloader-devel
    xtask build prodtest -m ${model} --bootloader-devel
    xtask build bootloader_ci -m ${model} --bootloader-devel
    xtask build bootloader -m ${model} --bootloader-devel
done