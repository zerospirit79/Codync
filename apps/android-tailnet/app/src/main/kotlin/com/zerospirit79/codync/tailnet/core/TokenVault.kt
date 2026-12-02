package com.zerospirit79.codync.tailnet.core

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * The host token at rest: AES/GCM with a key that never leaves Android Keystore.
 * If the Keystore refuses (a broken or reset device), the token is not written at
 * all and the app asks for it again next launch.
 */
class TokenVault(context: Context) {
    private val preferences = context.getSharedPreferences("tailnet-secret", Context.MODE_PRIVATE)
    private val alias = "codync-tailnet-token"

    fun save(token: String): Boolean {
        return try {
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.ENCRYPT_MODE, key())
            val encrypted = cipher.iv + cipher.doFinal(token.toByteArray(Charsets.UTF_8))
            preferences.edit().putString(KEY, Base64.encodeToString(encrypted, Base64.NO_WRAP)).commit()
        } catch (_: Exception) {
            preferences.edit().remove(KEY).commit()
            false
        }
    }

    fun exists(): Boolean = preferences.contains(KEY)

    fun load(): String? {
        val encoded = preferences.getString(KEY, null) ?: return null
        return try {
            val bytes = Base64.decode(encoded, Base64.NO_WRAP)
            if (bytes.size <= IV_BYTES) return null
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(TAG_BITS, bytes.copyOfRange(0, IV_BYTES)))
            String(cipher.doFinal(bytes.copyOfRange(IV_BYTES, bytes.size)), Charsets.UTF_8)
        } catch (_: Exception) {
            null
        }
    }

    fun clear() {
        preferences.edit().clear().commit()
        try {
            KeyStore.getInstance(PROVIDER).apply {
                load(null)
                if (containsAlias(alias)) deleteEntry(alias)
            }
        } catch (_: Exception) {
            // A missing key is already the state we want.
        }
    }

    private fun key(): SecretKey {
        val store = KeyStore.getInstance(PROVIDER).apply { load(null) }
        (store.getEntry(alias, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, PROVIDER)
        generator.init(
            KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build(),
        )
        return generator.generateKey()
    }

    private companion object {
        const val PROVIDER = "AndroidKeyStore"
        const val TRANSFORMATION = "AES/GCM/NoPadding"
        const val KEY = "token"
        const val IV_BYTES = 12
        const val TAG_BITS = 128
    }
}
