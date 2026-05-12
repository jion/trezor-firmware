#!/usr/bin/env python3

import os
from pathlib import Path

import click
import yaml

HERE = Path(__file__).parent
ROOT = HERE.parent.parent.resolve()
CONFIG_DIR = ROOT / "tests" / "tropic_model"
DEST_PATH = CONFIG_DIR / "config.yml"
BASE_CONFIG = CONFIG_DIR / "base_config.yml"

VENDOR_CONFIG_DIR = ROOT / "vendor" / "ts-tvl" / "model_configs" / "example_config"
EXTRA_FILES = [
    VENDOR_CONFIG_DIR / "tropic01_ese_certificate_1.pem",
    VENDOR_CONFIG_DIR / "tropic01_ese_private_key_1.pem",
    VENDOR_CONFIG_DIR / "tropic01_ese_public_key_1.pem",
]


@click.command()
@click.option("--check", is_flag=True)
def generate_config(check: bool) -> None:
    config_dict = {
        "s_t_priv": "tropic01_ese_private_key_1.pem",
        "s_t_pub": "tropic01_ese_public_key_1.pem",
        "x509_certificate": "tropic01_ese_certificate_1.pem",
        "debug_random_value": b"\x00\xc0\xff\xee",
        "riscv_fw_version": "1.0.0",  # Version of the RISCV Firmware (also know as Application FW) used in TS7 devices
        "spect_fw_version": "1.0.0",
    }

    base_config = yaml.safe_load(BASE_CONFIG.read_text())
    overlap = config_dict.keys() & base_config.keys()
    if overlap:
        raise click.ClickException(
            f"Key collision between base_config and generated config: {overlap}"
        )
    config = yaml.dump({**base_config, **config_dict})

    if check:
        if not DEST_PATH.exists():
            print(f"{DEST_PATH} missing")
            raise click.ClickException("Config file is missing")
        elif config != DEST_PATH.read_text():
            print(f"{DEST_PATH} is out of date")
            raise click.ClickException("Config file is out of date")
        for extra_file in EXTRA_FILES:
            extra_file_dest = CONFIG_DIR / extra_file.name
            if not extra_file_dest.exists():
                print(f"{extra_file_dest} missing")
                raise click.ClickException("Extra config file missing")
            elif extra_file.read_bytes() != extra_file_dest.read_bytes():
                print(f"{extra_file_dest} is out of date")
                raise click.ClickException("Extra config file is out of date")
    else:
        DEST_PATH.write_text(config)
        base_config_stat = BASE_CONFIG.stat()
        os.utime(
            DEST_PATH,
            ns=(base_config_stat.st_atime_ns, base_config_stat.st_mtime_ns),
        )

        for extra_file in EXTRA_FILES:
            extra_file_dest = CONFIG_DIR / extra_file.name
            extra_file_dest.write_bytes(extra_file.read_bytes())
            extra_file_stat = extra_file.stat()
            os.utime(
                extra_file_dest,
                ns=(extra_file_stat.st_atime_ns, extra_file_stat.st_mtime_ns),
            )


if __name__ == "__main__":
    generate_config()
