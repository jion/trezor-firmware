TARGET=thumbv7em-none-eabihf
RELEASE_DIR=target/$TARGET/release
ELF=$RELEASE_DIR/ethereum_rust
STRIPPED=$RELEASE_DIR/ethereum_rust.stripped

cargo build --release --target $TARGET
cargo size --release --target $TARGET --bin ethereum_rust -- -A
# cargo size --release --target $TARGET --bin ethereum_rust -- -B
# cargo readobj --release --target $TARGET --bin ethereum_rust -- -C -sW

cargo nm --release --target $TARGET --bin ethereum_rust -- --size-sort --print-size --demangle \
  | python3 ./tools/group_nm.py "$ELF" \
  > size_report.yml

# Strip: remove .rel.text (not needed, all relative/resolved)
arm-none-eabi-objcopy \
  --remove-section=.rel.text \
  --remove-section=".debug*" \
  --remove-section=".rel.debug*" \
  "$ELF" "$STRIPPED"
# Remove unreferenced symbols, zero names (loader only needs st_value)
python3 ./tools/zero_symnames.py "$STRIPPED" applet_main
# Compact: objcopy rewrites the ELF without dead padding
arm-none-eabi-objcopy "$STRIPPED" "$STRIPPED"
echo "=== Stripped binary ==="
ls -la "$STRIPPED"
arm-none-eabi-readelf -S "$STRIPPED" | python3 ./tools/format_sections.py
