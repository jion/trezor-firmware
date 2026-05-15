#!/usr/bin/env bash

set -euo pipefail

MODELS=(T3T1 T2T1 T3W1 T2B1 T3B1 D001 D002)
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CORE_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
XBUILD_DIR="${CORE_DIR}/build-xtask"

compare_elfs() {
    local model="$1"
    local left_elf="$2"
    local right_elf="$3"
    local output_file="$4"
    local left_name
    local error_file
    local status=0

    left_name="$(basename "${left_elf}")"
    printf "comparing %s %s... " "${model}" "${left_name}"

    if [[ ! -f "${left_elf}" ]]; then
        echo "error"
        echo "missing file: ${left_elf}" >&2
        : > "${output_file}"
        return 0
    fi

    if [[ ! -f "${right_elf}" ]]; then
        echo "error"
        echo "missing file: ${right_elf}" >&2
        : > "${output_file}"
        return 0
    fi

    error_file="$(mktemp)"

    set +e
    elfcmp "${left_elf}" "${right_elf}" > "${output_file}" 2>"${error_file}"
    status=$?
    set -e

    if [[ ${status} -eq 0 ]]; then
        rm -f "${error_file}"
        echo "same"
        return 0
    fi

    if [[ ${status} -eq 1 ]]; then
        rm -f "${error_file}"
        echo "diff"
        return 0
    fi

    echo "error"
    cat "${error_file}" >&2
    rm -f "${error_file}"
    echo "elfcmp failed for ${left_elf} vs ${right_elf} (exit ${status})" >&2
    return 0
}

for model in "${MODELS[@]}"; do
    out_dir="${SCRIPT_DIR}/diff/${model}"
    old_dir="${SCRIPT_DIR}/${model}"
    new_dir="${XBUILD_DIR}/artifacts/${model}"
    mkdir -p ${out_dir}

    compare_elfs ${model} ${old_dir}/firmware.elf ${new_dir}/firmware.elf ${out_dir}/firmware.cmp
    compare_elfs ${model} ${old_dir}/kernel.elf ${new_dir}/kernel.elf ${out_dir}/kernel.cmp
    if [[ -f ${old_dir}/secmon.elf ]]; then
        compare_elfs ${model} ${old_dir}/secmon.elf ${new_dir}/secmon.elf ${out_dir}/secmon.cmp
    fi
    compare_elfs ${model} ${old_dir}/bootloader.elf ${new_dir}/bootloader.elf ${out_dir}/bootloader.cmp
    compare_elfs ${model} ${old_dir}/bootloader_ci.elf ${new_dir}/bootloader_ci.elf ${out_dir}/bootloader_ci.cmp
    compare_elfs ${model} ${old_dir}/boardloader.elf ${new_dir}/boardloader.elf ${out_dir}/boardloader.cmp
    compare_elfs ${model} ${old_dir}/prodtest.elf ${new_dir}/prodtest.elf ${out_dir}/prodtest.cmp
done