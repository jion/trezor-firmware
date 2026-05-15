#!/usr/bin/env bash

set -euo pipefail

MODELS=(T3T1 T2T1 T3W1 T2B1 T3B1 D001 D002)
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CORE_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
BUILD_DIR="${CORE_DIR}/build"

for model in "${MODELS[@]}"; do
    model_name="${model^^}"
    model_dir="${SCRIPT_DIR}/${model_name}"

    make -C ${CORE_DIR} clean
    mkdir -p ${model_dir}

    echo "Building firmware for ${model_name}"
    (
        make -C ${CORE_DIR} build_firmware TREZOR_MODEL=${model_name} BOOTLOADER_DEVEL=1
        cp -f ${BUILD_DIR}/firmware/firmware.elf ${model_dir}/
        cp -f ${BUILD_DIR}/kernel/kernel.elf ${model_dir}/
        if [[ -f ${BUILD_DIR}/secmon/secmon.elf ]]; then
            cp -f ${BUILD_DIR}/secmon/secmon.elf ${model_dir}/
        fi
    )

    echo "Building boardloader for ${model_name}"
    (
        make -C ${CORE_DIR} build_boardloader TREZOR_MODEL=${model_name} BOOTLOADER_DEVEL=1
        cp -f ${BUILD_DIR}/boardloader/boardloader.elf ${model_dir}/
    )

    echo "Building bootloader for ${model_name}"
    (
        make -C ${CORE_DIR} build_bootloader TREZOR_MODEL=${model_name} BOOTLOADER_DEVEL=1
        cp -f ${BUILD_DIR}/bootloader/bootloader.elf ${model_dir}/
    )

    echo "Building bootloader_ci for ${model_name}"
    (
        make -C ${CORE_DIR} build_bootloader_ci TREZOR_MODEL=${model_name} BOOTLOADER_DEVEL=1
        cp -f ${BUILD_DIR}/bootloader_ci/bootloader.elf ${model_dir}/bootloader_ci.elf
    )

    echo "Building prodtest for ${model_name}"
    (
        make -C ${CORE_DIR} build_prodtest TREZOR_MODEL=${model_name} BOOTLOADER_DEVEL=1
        cp -f ${BUILD_DIR}/prodtest/prodtest.elf ${model_dir}/
    )

done