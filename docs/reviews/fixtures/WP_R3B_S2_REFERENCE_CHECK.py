#!/usr/bin/env python3
"""Independent reference verification for WP-R3B S-2 vectors.

Reads WP_R3B_S2_TEST_RESULTS.json (captured from the isolated Rust harness) and recomputes
canonical encoding, IDs, SPKI hashes, HMACs and Ed25519 signatures from the
written protocol description using Python hashlib/hmac/cryptography.
"""
import base64
import hashlib
import hmac
import json
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

ROOT = Path(__file__).resolve().parent
RESULTS = json.loads((ROOT / "WP_R3B_S2_TEST_RESULTS.json").read_text())
V = RESULTS["vectors"]


def sha256(data: bytes) -> bytes:
    return hashlib.sha256(data).digest()


def lp(data: bytes) -> bytes:
    assert len(data) <= 65535
    return len(data).to_bytes(2, "big") + data


def lps(text: str) -> bytes:
    return lp(text.encode("utf-8"))


def lpu8(value: int) -> bytes:
    return lp(bytes([value]))


def lp_list(items):
    canonical = sorted(set(items))
    return len(canonical).to_bytes(2, "big") + b"".join(lps(item) for item in canonical)


def hmac_sha256(key: bytes, data: bytes) -> bytes:
    return hmac.new(key, data, hashlib.sha256).digest()


def b64u_encode(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode("ascii")


def fixed_bytes(label: str) -> bytes:
    return sha256(f"wp-r3b-s2:{label}".encode())


def pub_from_seed(seed: bytes) -> bytes:
    return Ed25519PrivateKey.from_private_bytes(seed).public_key().public_bytes_raw()


def sign_seed(seed: bytes, message: bytes) -> bytes:
    return Ed25519PrivateKey.from_private_bytes(seed).sign(message)


def sign_labeled(seed: bytes, label: str, payload: bytes) -> bytes:
    return sign_seed(seed, lps(label) + payload)


def host_id_from_pub(pub: bytes) -> str:
    digest = sha256(lps("veyra:host-id:v1") + lp(pub))
    return "host_" + digest[:16].hex()


def device_id_from_pub(pub: bytes) -> str:
    digest = sha256(lps("veyra:device-id:v1") + lp(pub))
    return "dev_" + digest[:16].hex()


def spki(pub: bytes) -> bytes:
    prefix = bytes.fromhex("302a300506032b6570032100")
    assert len(pub) == 32
    return prefix + pub


def shared_ctx(v, protocol_version, pairing_id, mode, spki_hash, client_nonce,
               device_pub, device_name, requested_scopes):
    return (
        lps("veyra-pair-v1")
        + lpu8(v)
        + lps(protocol_version)
        + lps(pairing_id)
        + lps(mode)
        + lp(spki_hash)
        + lp(client_nonce)
        + lp(device_pub)
        + lps(device_name)
        + lp_list(requested_scopes)
    )


def t0(v, protocol_version, mode, pairing_id, host_id, spki_hash, client_nonce,
       device_pub, device_name, requested_scopes):
    return sha256(
        lps("veyra-pair-claim-v1")
        + lpu8(v)
        + lps(protocol_version)
        + lps(mode)
        + lps(pairing_id)
        + lps(host_id)
        + lp(spki_hash)
        + lp(client_nonce)
        + lp(device_pub)
        + lps(device_name)
        + lp_list(requested_scopes)
    )


def transcript(v, protocol_version, pairing_id, mode, host_id, host_pub, spki_hash,
               host_name, client_nonce, host_nonce, device_pub, device_name,
               requested_scopes, granted_scopes, msg_a, msg_b):
    return sha256(
        lps("veyra-pair-transcript-v1")
        + lpu8(v)
        + lps(protocol_version)
        + lps(pairing_id)
        + lps(mode)
        + lps(host_id)
        + lp(host_pub)
        + lp(spki_hash)
        + lps(host_name)
        + lp(client_nonce)
        + lp(host_nonce)
        + lp(device_pub)
        + lps(device_name)
        + lp_list(requested_scopes)
        + lp_list(granted_scopes)
        + lp(msg_a)
        + lp(msg_b)
    )


def hmac_labeled(key: bytes, label: str, payload: bytes) -> bytes:
    return hmac_sha256(key, lps(label) + payload)


def check(label, actual, expected):
    assert actual == expected, f"{label} mismatch: {actual!r} != {expected!r}"
    return 1


def main():
    ids = V["identities"]
    qr = V["qr_transcript"]
    code = V["code_transcript"]
    auth = V["auth_contract"]
    count = 0

    host_seed = fixed_bytes("host-key")
    device_seed = fixed_bytes("device-key")
    host_pub = pub_from_seed(host_seed)
    device_pub = pub_from_seed(device_seed)
    host_id = host_id_from_pub(host_pub)
    device_id = device_id_from_pub(device_pub)
    spki_der = spki(host_pub)
    spki_hash = sha256(spki_der)
    count += check("host_seed", ids["host_seed_hex"], host_seed.hex())
    count += check("device_seed", ids["device_seed_hex"], device_seed.hex())
    count += check("host_pub", ids["host_pub_hex"], host_pub.hex())
    count += check("device_pub", ids["device_pub_hex"], device_pub.hex())
    count += check("host_id", ids["host_id"], host_id)
    count += check("device_id", ids["device_id"], device_id)
    count += check("spki_der", ids["spki_der_hex"], spki_der.hex())
    count += check("spki_sha256", ids["spki_sha256_hex"], spki_hash.hex())

    pairing_id = qr["pairing_id"]
    pairing_secret = fixed_bytes("pairing-secret")
    client_nonce = fixed_bytes("client-nonce")
    host_nonce = fixed_bytes("host-nonce")
    requested = ["chat", "models.read"]
    host_name = "Living Room PC"
    device_name = "Alice's phone"
    count += check("pairing_secret", qr["pairing_secret_hex"], pairing_secret.hex())
    count += check("client_nonce", qr["client_nonce_hex"], client_nonce.hex())
    count += check("host_nonce", qr["host_nonce_hex"], host_nonce.hex())
    count += check("pairing_id", pairing_id, "pair_" + fixed_bytes("pairing-id")[:16].hex())

    t0_qr = t0(1, "1.0", "qr", pairing_id, host_id, spki_hash, client_nonce,
               device_pub, device_name, requested)
    proof_qr = hmac_labeled(pairing_secret, "veyra-pair-claim-v1", t0_qr)
    t_qr = transcript(1, "1.0", pairing_id, "qr", host_id, host_pub, spki_hash,
                      host_name, client_nonce, host_nonce, device_pub, device_name,
                      requested, requested, b"", b"")
    count += check("t0_qr", qr["t0_hex"], t0_qr.hex())
    count += check("client_proof", qr["client_proof_hex"], proof_qr.hex())
    count += check("t_qr", qr["t_hex"], t_qr.hex())
    count += check("host_confirm_qr", qr["host_confirm_hex"],
                   hmac_labeled(pairing_secret, "veyra-pair-confirm-host-v1", t_qr).hex())
    count += check("client_confirm_qr", qr["client_confirm_hex"],
                   hmac_labeled(pairing_secret, "veyra-pair-confirm-client-v1", t_qr).hex())
    count += check("host_signature_qr", qr["host_signature_hex"],
                   sign_labeled(host_seed, "veyra-pair-host-sig-v1", t_qr).hex())
    count += check("device_signature_qr", qr["device_signature_hex"],
                   sign_labeled(device_seed, "veyra-pair-device-sig-v1", t_qr).hex())
    cred_input = (
        lp(bytes([1]))
        + lps("1.0")
        + lps(host_id)
        + lps(device_id)
        + lp(device_pub)
        + lps(device_name)
        + lp_list(requested)
        + lps("2026-12-25T12:00:00.000Z")
    )
    count += check("credential_signature", qr["credential_signature_hex"],
                   sign_labeled(host_seed, "veyra-device-credential-v1", cred_input).hex())

    # Code-mode transcript and confirmations use the captured SPAKE2 messages and K.
    msg_a = bytes.fromhex(code["spake2_msg_a_hex"])
    msg_b = bytes.fromhex(code["spake2_msg_b_hex"])
    shared_key = bytes.fromhex(code["shared_key_hex"])
    id_a = lps("veyra-pair-client-v1") + shared_ctx(
        1, "1.0", pairing_id, "code", spki_hash, client_nonce, device_pub, device_name, requested
    )
    id_b = lps("veyra-pair-host-v1") + shared_ctx(
        1, "1.0", pairing_id, "code", spki_hash, client_nonce, device_pub, device_name, requested
    )
    t_code = transcript(1, "1.0", pairing_id, "code", host_id, host_pub, spki_hash,
                        host_name, client_nonce, host_nonce, device_pub, device_name,
                        requested, requested, msg_a, msg_b)
    count += check("code_msg_a_len", len(msg_a), 33)
    count += check("code_msg_b_len", len(msg_b), 33)
    count += check("code_msg_a_tag", msg_a[0], 0x41)
    count += check("code_msg_b_tag", msg_b[0], 0x42)
    count += check("code_password", code["password_hex"],
                   (b"veyra-pair-code-v1:" + code["short_code"].encode()).hex())
    count += check("code_t", code["t_hex"], t_code.hex())
    count += check("code_host_confirm", code["host_confirm_hex"],
                   hmac_labeled(shared_key, "veyra-pair-confirm-host-v1", t_code).hex())
    count += check("code_client_confirm", code["client_confirm_hex"],
                   hmac_labeled(shared_key, "veyra-pair-confirm-client-v1", t_code).hex())
    count += check("code_host_signature", code["host_signature_hex"],
                   sign_labeled(host_seed, "veyra-pair-host-sig-v1", t_code).hex())
    count += check("code_device_signature", code["device_signature_hex"],
                   sign_labeled(device_seed, "veyra-pair-device-sig-v1", t_code).hex())
    assert len(id_a) > 0 and len(id_b) > 0

    # Auth contract vector: direct Ed25519 over the domain-prefixed input (no extra label).
    challenge_id = auth["challenge_id"]
    auth_nonce = fixed_bytes("auth-nonce")
    count += check("auth_challenge_id", challenge_id,
                   "chl_" + fixed_bytes("challenge-id")[:16].hex())
    count += check("auth_nonce", auth["nonce_hex"], auth_nonce.hex())
    auth_input = (
        lps("veyra-auth-v1") + lps(host_id) + lps(device_id) + lps(challenge_id)
        + lp(auth_nonce) + lps("1.0")
    )
    count += check("auth_input", auth["signing_input_hex"], auth_input.hex())
    count += check("auth_signature", auth["signature_hex"],
                   sign_seed(device_seed, auth_input).hex())
    count += check("example_token", auth["example_token"], "vst_" + b64u_encode(fixed_bytes("session-token")))
    count += check("token_sha256", auth["token_sha256_hex"],
                   sha256(auth["example_token"].encode()).hex())

    # RFC 8032 TEST 1 sanity check in Python cryptography.
    rfc_seed = bytes.fromhex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")
    rfc_sig = sign_seed(rfc_seed, b"")
    count += check("rfc8032_sig", rfc_sig.hex(),
                   "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b")
    count += check("rfc8032_pub", pub_from_seed(rfc_seed).hex(),
                   "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")

    summary = {
        "checks": count,
        "status": "ok",
        "note": "Independent Python recomputation of canonical encodings, IDs, SPKI hashes, HMACs, Ed25519 signatures and RFC 8032 vector; SPAKE2 agreement cross-checked in Rust harness only.",
    }
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
