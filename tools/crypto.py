"""Offline educational operations. Keys live only for the duration of one run."""
import hashlib
import math
import sys
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import mlkem, mldsa, x25519
from cryptography.hazmat.primitives.kdf.hkdf import HKDF

mode = sys.argv[1]
message = sys.stdin.buffer.read(4096)
if mode in {"1", "4"}:
    alice, bob = (x25519.X25519PrivateKey.generate() for _ in range(2))
    left, right = alice.exchange(bob.public_key()), bob.exchange(alice.public_key())
    assert left == right
    print("X25519   /   agreement verified on both sides")
if mode in {"2", "4"}:
    recipient = mlkem.MLKEM768PrivateKey.generate()
    secret, ciphertext = recipient.public_key().encapsulate()
    recovered = recipient.decapsulate(ciphertext)
    assert secret == recovered
    print(f"ML-KEM-768   /   {len(ciphertext)}-byte encapsulation\nRecovered the same {len(secret)}-byte shared secret.")
if mode == "3":
    signer = mldsa.MLDSA65PrivateKey.generate()
    signature = signer.sign(message)
    signer.public_key().verify(signature, message)
    try:
        signer.public_key().verify(signature, message + b".")
    except InvalidSignature:
        print(f"ML-DSA-65   /   {len(signature)}-byte signature\nOriginal verified. Altered message rejected.")
    else:
        raise AssertionError("Modified message unexpectedly verified")
if mode == "4":
    def derive(material):
        return HKDF(algorithm=hashes.SHA256(), length=32, salt=None,
                    info=b"ARCHIMEDES educational hybrid v1").derive(material)
    assert derive(left + secret) == derive(right + recovered)
    print("Hybrid experiment   /   HKDF-SHA256\nBoth parties derived matching keys from two shared secrets.\nEducational composition, without an authenticated transport.")
if mode == "5":
    p = sum(b.bit_count() for b in message) / max(1, len(message) * 8)
    entropy = -sum(x * math.log2(x) for x in (p, 1-p) if x)
    print(f"SHA-256\n{hashlib.sha256(message).hexdigest()}\n\nEmpirical binary entropy {entropy:.4f} bits/bit. This statistic ignores correlations.")
