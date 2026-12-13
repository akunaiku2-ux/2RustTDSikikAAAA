package app.tgcloud.drive.data

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.GeneralSecurityException
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Supplies the 32-byte master key that the index key is derived from. */
interface Vault {
    /**
     * The master key, or `null` when it cannot be produced (no Keystore, a
     * failed unwrap). Returning `null` rather than a fallback keeps key
     * material out of places the platform cannot protect.
     */
    fun masterKey(): ByteArray?
}

/**
 * Wraps the master key with an Android Keystore AES-256-GCM key.
 *
 * The wrapped blob lives in the app's private `SharedPreferences`; the wrapping
 * key never leaves the Keystore. On first use a random master key is generated
 * and stored, so there is no passphrase prompt on every launch.
 */
class KeyStoreVault(private val context: Context) : Vault {

    private val keyStore by lazy {
        KeyStore.getInstance(KEYSTORE).apply { load(null) }
    }

    private val preferences by lazy {
        context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
    }

    override fun masterKey(): ByteArray? {
        val stored = preferences.getString(KEY_WRAPPED, null) ?: provision() ?: return null
        val key = keyStore.getKey(KEY_ALIAS, null) as? SecretKey ?: return null
        return unwrap(decode(stored), key)
    }

    /** Generates and stores a wrapped master key; returns the stored encoding. */
    private fun provision(): String? {
        val key = keyStore.getKey(KEY_ALIAS, null) as? SecretKey ?: generateKey() ?: return null
        val master = ByteArray(MASTER_LEN)
        SecureRandom().nextBytes(master)
        val sealed = wrap(master, key) ?: return null
        val encoded = Base64.encodeToString(sealed, Base64.NO_WRAP)
        preferences.edit().putString(KEY_WRAPPED, encoded).apply()
        return encoded
    }

    private fun generateKey(): SecretKey? = try {
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
        generator.init(
            KeyGenParameterSpec.Builder(
                KEY_ALIAS,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(MASTER_LEN * 8)
                .build(),
        )
        generator.generateKey()
    } catch (_: GeneralSecurityException) {
        null
    }

    private fun wrap(plain: ByteArray, key: SecretKey): ByteArray? = try {
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, key)
        val iv = cipher.iv
        iv + cipher.doFinal(plain)
    } catch (_: GeneralSecurityException) {
        null
    }

    private fun unwrap(sealed: ByteArray, key: SecretKey): ByteArray? = try {
        if (sealed.size <= IV_LEN) return null
        val iv = sealed.copyOfRange(0, IV_LEN)
        val body = sealed.copyOfRange(IV_LEN, sealed.size)
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(TAG_BITS, iv))
        cipher.doFinal(body)
    } catch (_: GeneralSecurityException) {
        null
    }

    private fun decode(value: String): ByteArray =
        Base64.decode(value, Base64.NO_WRAP)

    private companion object {
        const val KEYSTORE = "AndroidKeyStore"
        const val PREFERENCES = "tgcloud.vault"
        const val KEY_ALIAS = "tgcloud.master.wrap"
        const val KEY_WRAPPED = "wrapped_master"
        const val TRANSFORMATION = "AES/GCM/NoPadding"
        const val MASTER_LEN = 32
        const val IV_LEN = 12
        const val TAG_BITS = 128
    }
}
