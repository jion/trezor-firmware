from micropython import const
from typing import TYPE_CHECKING

from .keychain import PATTERNS_ADDRESS, with_keychain_from_path

if TYPE_CHECKING:
    from trezor.messages import EthereumAuth7702Signature, EthereumSignAuth7702

    from apps.common.keychain import Keychain

    from .definitions import Definitions

_MAGIC_7702 = const(5)


@with_keychain_from_path(*PATTERNS_ADDRESS)
async def sign_auth_7702(
    msg: EthereumSignAuth7702,
    keychain: Keychain,
    defs: Definitions,
) -> EthereumAuth7702Signature:
    from trezor import TR
    from trezor.crypto import rlp  # local_cache_global
    from trezor.crypto.hashlib import sha3_256
    from trezor.enums import ButtonRequestType
    from trezor.ui.layouts import confirm_properties
    from trezor.utils import HashWriter

    from apps.common import paths

    from .helpers import bytes_from_address

    await paths.validate_path(keychain, msg.address_n)

    await confirm_properties(
        br_name="ethereum/auth7702",
        title="EIP 7702 Authentication",
        props=(
            (TR.cardano__delegating_to, msg.delegate, True),
            (TR.cardano__nonce, str(msg.nonce), False),
            (TR.ethereum__approve_chain_id, str(msg.chain_id), False),
        ),
        hold=True,
        br_code=ButtonRequestType.ConfirmOutput,
    )

    fields: tuple[rlp.RLPItem, ...] = (
        msg.chain_id,
        bytes_from_address(msg.delegate),
        msg.nonce,
    )

    sha = HashWriter(sha3_256(keccak=True))
    sha.append(_MAGIC_7702)
    length = 0
    for field in fields:
        length += rlp.length(field)
    rlp.write_header(sha, length, rlp.LIST_HEADER_BYTE)
    for field in fields:
        rlp.write(sha, field)

    digest = sha.get_digest()
    result = _sign_digest(msg, keychain, digest)

    return result


def _sign_digest(
    msg: EthereumSignAuth7702, keychain: Keychain, digest: bytes
) -> EthereumAuth7702Signature:
    from trezor.crypto.curve import secp256k1
    from trezor.messages import EthereumAuth7702Signature

    node = keychain.derive(msg.address_n)
    signature = secp256k1.sign(
        node.private_key(), digest, False, secp256k1.CANONICAL_SIG_ETHEREUM
    )

    req = EthereumAuth7702Signature(
        signature_v=signature[0] - 27,
        signature_r=signature[1:33],
        signature_s=signature[33:],
    )

    return req
