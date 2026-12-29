package app.pluto.mobile

// What only this phone can read (Web Push, RFC 8291 over RFC 8188): the server
// encrypts each alert for these keys, and the push service carries it without
// reading it. The ciphers are the platform's. A message that was changed, or
// that someone else wrote without the secret, does not open.

import java.math.BigInteger
import java.nio.ByteBuffer
import java.security.AlgorithmParameters
import java.security.GeneralSecurityException
import java.security.KeyFactory
import java.security.KeyPairGenerator
import java.security.SecureRandom
import java.security.interfaces.ECPrivateKey
import java.security.interfaces.ECPublicKey
import java.security.spec.ECFieldFp
import java.security.spec.ECGenParameterSpec
import java.security.spec.ECParameterSpec
import java.security.spec.ECPoint
import java.security.spec.ECPrivateKeySpec
import java.security.spec.ECPublicKeySpec
import java.util.Base64
import javax.crypto.Cipher
import javax.crypto.KeyAgreement
import javax.crypto.Mac
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec

// The private number, the public point (uncompressed, 65 bytes) and the secret
// that the server knows too.
class PushKeys(val secret: ByteArray, val point: ByteArray, val auth: ByteArray) {
    // As the server takes them.
    val p256dh: String get() = base64(point)
    val authText: String get() = base64(auth)

    // The text of `message`; none when it is not for these keys.
    fun open(message: ByteArray): String? = try {
        read(message)
    } catch (_: GeneralSecurityException) {
        null
    } catch (_: java.nio.BufferUnderflowException) {
        null
    }

    private fun read(message: ByteArray): String? {
        val bytes = ByteBuffer.wrap(message)
        val salt = bytes.take(SALT)
        val record = bytes.int
        val sender = bytes.take(bytes.get().toInt() and 0xff)
        val sealed = bytes.take(bytes.remaining())
        // A push message is one record, of a byte at least and the cipher's tag.
        if (sealed.size !in TAG + 1..record || sender.size != POINT) return null

        val agreement = KeyAgreement.getInstance("ECDH")
        val keys = KeyFactory.getInstance("EC")
        agreement.init(keys.generatePrivate(ECPrivateKeySpec(BigInteger(1, secret), CURVE)))
        agreement.doPhase(keys.generatePublic(ECPublicKeySpec(pointOf(sender) ?: return null, CURVE)), true)
        val info = "WebPush: info\u0000".toByteArray() + point + sender
        val shared = derived(auth, agreement.generateSecret(), info, 32)
        val key = derived(salt, shared, "Content-Encoding: aes128gcm\u0000".toByteArray(), 16)
        val nonce = derived(salt, shared, "Content-Encoding: nonce\u0000".toByteArray(), 12)

        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, SecretKeySpec(key, "AES"), GCMParameterSpec(128, nonce))
        val plain = cipher.doFinal(sealed)
        // The last record ends with a 2, then zeros.
        val end = plain.indexOfLast { it != 0.toByte() }
        return if (end < 0 || plain[end] != 2.toByte()) null else String(plain, 0, end, Charsets.UTF_8)
    }

    companion object {
        private const val SALT = 16
        private const val POINT = 65
        private const val TAG = 16

        private val CURVE: ECParameterSpec = AlgorithmParameters.getInstance("EC").run {
            init(ECGenParameterSpec("secp256r1"))
            getParameterSpec(ECParameterSpec::class.java)
        }

        fun make(): PushKeys {
            val pair = KeyPairGenerator.getInstance("EC").run {
                initialize(ECGenParameterSpec("secp256r1"))
                generateKeyPair()
            }
            val public = (pair.public as ECPublicKey).w
            val point = byteArrayOf(4) + number(public.affineX) + number(public.affineY)
            val auth = ByteArray(16).also(SecureRandom()::nextBytes)
            return PushKeys(number((pair.private as ECPrivateKey).s), point, auth)
        }

        fun base64(bytes: ByteArray): String = Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)

        // `number` in 32 bytes.
        private fun number(number: BigInteger): ByteArray {
            val bytes = number.toByteArray()
            return ByteArray(32) { bytes.getOrElse(bytes.size - 32 + it) { 0 } }
        }

        // The point of the sender's key; none when it is not on the curve, for
        // the platform may not check it and one made up would tell of the secret.
        private fun pointOf(bytes: ByteArray): ECPoint? {
            if (bytes[0] != 4.toByte()) return null
            val x = BigInteger(1, bytes.copyOfRange(1, 33))
            val y = BigInteger(1, bytes.copyOfRange(33, 65))
            val curve = CURVE.curve
            val p = (curve.field as ECFieldFp).p
            if (x >= p || y >= p) return null
            val right = x.pow(3).add(curve.a.multiply(x)).add(curve.b)
            return if (y.pow(2).subtract(right).mod(p).signum() == 0) ECPoint(x, y) else null
        }

        // HKDF (RFC 5869), for one block at most.
        private fun derived(salt: ByteArray, secret: ByteArray, info: ByteArray, length: Int): ByteArray {
            val mac = Mac.getInstance("HmacSHA256")
            mac.init(SecretKeySpec(salt, "HmacSHA256"))
            val key = mac.doFinal(secret)
            mac.init(SecretKeySpec(key, "HmacSHA256"))
            return mac.doFinal(info + 1).copyOf(length)
        }

        private fun ByteBuffer.take(length: Int) = ByteArray(length).also(::get)
    }
}
