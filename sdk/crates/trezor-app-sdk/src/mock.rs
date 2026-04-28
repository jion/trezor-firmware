use keccak_hash::keccak_256;

use crate::low_level_api::ffi::*;

#[cfg(any(test, feature = "test"))]
const DUMMY_BIGNUM256: bignum256 = bignum256 { val: [0; 9] };

#[cfg(any(test, feature = "test"))]
const DUMMY_CURVE_POINT: curve_point = curve_point {
    x: DUMMY_BIGNUM256,
    y: DUMMY_BIGNUM256,
};

#[cfg(any(test, feature = "test"))]
static DUMMY_ECDSA_CURVE: ecdsa_curve = ecdsa_curve {
    prime: DUMMY_BIGNUM256,
    G: DUMMY_CURVE_POINT,
    order: DUMMY_BIGNUM256,
    order_half: DUMMY_BIGNUM256,
    a: 0,
    b: DUMMY_BIGNUM256,
};

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_ed25519_cosi_combine_publickeys(
    _res: *mut core::ffi::c_uchar,
    _pks: *const ed25519_public_key,
    _n: usize,
) -> core::ffi::c_int {
    0
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_ed25519_sign_open(
    _m: *const u8,
    _mlen: usize,
    _pk: *const u8,
    _rs: *const u8,
) -> core::ffi::c_int {
    0
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_sha3_256(_data: *const u8, _len: usize, _digest: *mut u8) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_keccak_256(data: *const u8, len: usize, digest: *mut u8) {
    if digest.is_null() {
        return;
    }

    let input: &[u8] = if data.is_null() || len == 0 {
        &[]
    } else {
        unsafe { core::slice::from_raw_parts(data, len) }
    };

    let output: &mut [u8] = unsafe { core::slice::from_raw_parts_mut(digest, 32) };
    keccak_hash::keccak_256(input, output);
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_sha256_init(_arg1: *mut SHA256_CTX) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_sha256_update(_arg1: *mut SHA256_CTX, _arg2: *const u8, _arg3: usize) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_sha256_final(_arg1: *mut SHA256_CTX, _arg2: *mut u8) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_sha512_init(_arg1: *mut SHA512_CTX) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_sha512_update(_arg1: *mut SHA512_CTX, _arg2: *const u8, _arg3: usize) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_sha512_final(_arg1: *mut SHA512_CTX, _arg2: *mut u8) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_hmac_sha256_init(
    _hctx: *mut HMAC_SHA256_CTX,
    _key: *const u8,
    _keylen: u32,
) {
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_hmac_sha256_update(
    _hctx: *mut HMAC_SHA256_CTX,
    _msg: *const u8,
    _msglen: u32,
) {
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_hmac_sha256_final(_hctx: *mut HMAC_SHA256_CTX, _hmac: *mut u8) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_ecdsa_recover_pub_from_sig(
    _curve: *const ecdsa_curve,
    _pub_key: *mut u8,
    _sig: *const u8,
    _digest: *const u8,
    _recid: core::ffi::c_int,
) -> core::ffi::c_int {
    1
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_ecdsa_verify_digest(
    _curve: *const ecdsa_curve,
    _pub_key: *const u8,
    _sig: *const u8,
    _digest: *const u8,
) -> core::ffi::c_int {
    1
}

#[cfg(any(test, feature = "test"))]
pub static DUMMY_TREZOR_CRYPTO_V1: trezor_crypto_v1_t = trezor_crypto_v1_t {
    ed25519_cosi_combine_publickeys: dummy_ed25519_cosi_combine_publickeys,
    ed25519_sign_open: dummy_ed25519_sign_open,
    sha3_256: dummy_sha3_256,
    keccak_256: dummy_keccak_256,
    sha256_Init: dummy_sha256_init,
    sha256_Update: dummy_sha256_update,
    sha256_Final: dummy_sha256_final,
    sha512_Init: dummy_sha512_init,
    sha512_Update: dummy_sha512_update,
    sha512_Final: dummy_sha512_final,
    hmac_sha256_Init: dummy_hmac_sha256_init,
    hmac_sha256_Update: dummy_hmac_sha256_update,
    hmac_sha256_Final: dummy_hmac_sha256_final,
    ecdsa_recover_pub_from_sig: dummy_ecdsa_recover_pub_from_sig,
    ecdsa_verify_digest: dummy_ecdsa_verify_digest,
    secp256k1: &DUMMY_ECDSA_CURVE as *const ecdsa_curve,
    nist256p1: &DUMMY_ECDSA_CURVE as *const ecdsa_curve,
};

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_system_exit(_exitcode: core::ffi::c_int) -> ! {
    panic!("dummy_system_exit")
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_system_exit_error(
    _title: *const core::ffi::c_char,
    _message: *const core::ffi::c_char,
    _footer: *const core::ffi::c_char,
) -> ! {
    panic!("dummy_system_exit_error")
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_system_exit_error_ex(
    _title: *const core::ffi::c_char,
    _title_len: usize,
    _message: *const core::ffi::c_char,
    _message_len: usize,
    _footer: *const core::ffi::c_char,
    _footer_len: usize,
) -> ! {
    panic!("dummy_system_exit_error_ex")
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_system_exit_fatal(
    _message: *const core::ffi::c_char,
    _file: *const core::ffi::c_char,
    _line: core::ffi::c_int,
) -> ! {
    panic!("dummy_system_exit_fatal")
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_system_exit_fatal_ex(
    _message: *const core::ffi::c_char,
    _message_len: usize,
    _file: *const core::ffi::c_char,
    _file_len: usize,
    _line: core::ffi::c_int,
) -> ! {
    panic!("dummy_system_exit_fatal_ex")
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_dbg_console_write(_data: *const core::ffi::c_void, _size: usize) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_systick_ms() -> u32 {
    0
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_sysevents_poll(
    _awaited: *const sysevents_t,
    _signalled: *mut sysevents_t,
    _deadline: u32,
) {
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_syshandle_read(
    _handle: syshandle_t,
    _buffer: *mut core::ffi::c_void,
    _buffer_size: usize,
) -> isize {
    -1
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_ipc_register(
    _remote: systask_id_t,
    _buffer: *mut core::ffi::c_void,
    _size: usize,
) -> bool {
    false
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_ipc_unregister(_remote: systask_id_t) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_ipc_try_receive(_msg: *mut ipc_message_t) -> bool {
    false
}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_ipc_message_free(_msg: *mut ipc_message_t) {}

#[cfg(any(test, feature = "test"))]
unsafe extern "C" fn dummy_ipc_send(
    _remote: systask_id_t,
    _fn_: u32,
    _data: *const core::ffi::c_void,
    _data_size: usize,
) -> bool {
    false
}

#[cfg(any(test, feature = "test"))]
pub static DUMMY_TREZOR_API_V1: trezor_api_v1_t = trezor_api_v1_t {
    system_exit: dummy_system_exit,
    system_exit_error: dummy_system_exit_error,
    system_exit_error_ex: dummy_system_exit_error_ex,
    system_exit_fatal: dummy_system_exit_fatal,
    system_exit_fatal_ex: dummy_system_exit_fatal_ex,
    dbg_console_write: dummy_dbg_console_write,
    systick_ms: dummy_systick_ms,
    sysevents_poll: dummy_sysevents_poll,
    syshandle_read: dummy_syshandle_read,
    ipc_register: dummy_ipc_register,
    ipc_unregister: dummy_ipc_unregister,
    ipc_try_receive: dummy_ipc_try_receive,
    ipc_message_free: dummy_ipc_message_free,
    ipc_send: dummy_ipc_send,
    trezor_crypto_v1_t: &DUMMY_TREZOR_CRYPTO_V1 as *const trezor_crypto_v1_t,
};

#[cfg(any(test, feature = "test"))]
pub unsafe extern "C" fn dummy_trezor_api_getter_t(version: u32) -> *const core::ffi::c_void {
    if version == TREZOR_API_VERSION_1 {
        &DUMMY_TREZOR_API_V1 as *const _ as *const core::ffi::c_void
    } else {
        core::ptr::null()
    }
}

#[cfg(any(test, feature = "test"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdk_init(
    api_get: crate::low_level_api::ffi::trezor_api_getter_t,
) -> core::ffi::c_int {
    // SAFETY: trusting the caller of applet_main to provide us with a valid getter
    unsafe { crate::low_level_api::init(api_get) };
    0
}
