package com.soundcloud.desktop.android

import android.content.Context
import android.content.SharedPreferences
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.util.Log
import java.security.InvalidAlgorithmParameterException
import java.security.KeyStore
import javax.crypto.AEADBadTagException
import javax.crypto.BadPaddingException
import javax.crypto.Cipher
import javax.crypto.IllegalBlockSizeException
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Application-secret vault backed by Android Keystore (AES-256-GCM).
 * Ciphertexts live in private SharedPreferences; the key never leaves the Keystore.
 */
object AndroidKeyStoreVault {
    private const val TAG = "SCD-KeyStore"
    private const val KEYSTORE = "AndroidKeyStore"
    private const val KEY_ALIAS = "scd_master_key_v1"
    private const val PREFS = "scd_keystore_vault"
    private const val GCM_TAG_BITS = 128

    private val lock = Any()

    @Volatile
    private var prefs: SharedPreferences? = null

    fun attach(context: Context) {
        prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
    }

    @JvmStatic
    fun load(name: String): String? = synchronized(lock) {
        val store = prefs ?: throw IllegalStateException("AndroidKeyStoreVault is not attached")
        val encoded = store.getString(name, null) ?: return null
        val parts = encoded.split(':', limit = 2)
        if (parts.size != 2) {
            Log.w(TAG, "removing malformed secret $name")
            store.edit().remove(name).apply()
            return null
        }
        return try {
            val iv = Base64.decode(parts[0], Base64.NO_WRAP)
            val cipherText = Base64.decode(parts[1], Base64.NO_WRAP)
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, getOrCreateKey(), GCMParameterSpec(GCM_TAG_BITS, iv))
            String(cipher.doFinal(cipherText), Charsets.UTF_8)
        } catch (error: AEADBadTagException) {
            removeCorrupt(store, name, error)
            null
        } catch (error: BadPaddingException) {
            removeCorrupt(store, name, error)
            null
        } catch (error: IllegalBlockSizeException) {
            removeCorrupt(store, name, error)
            null
        } catch (error: InvalidAlgorithmParameterException) {
            removeCorrupt(store, name, error)
            null
        } catch (error: IllegalArgumentException) {
            removeCorrupt(store, name, error)
            null
        } catch (error: Throwable) {
            Log.w(TAG, "cannot decrypt $name: ${error.message}")
            throw error
        }
    }

    private fun removeCorrupt(store: SharedPreferences, name: String, error: Throwable) {
        Log.w(TAG, "removing corrupt secret $name: ${error.message}")
        store.edit().remove(name).apply()
    }

    @JvmStatic
    fun save(name: String, value: String): Boolean = synchronized(lock) {
        val store = prefs ?: return false
        return try {
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.ENCRYPT_MODE, getOrCreateKey())
            val cipherText = cipher.doFinal(value.toByteArray(Charsets.UTF_8))
            val encoded =
                Base64.encodeToString(cipher.iv, Base64.NO_WRAP) +
                    ":" +
                    Base64.encodeToString(cipherText, Base64.NO_WRAP)
            store.edit().putString(name, encoded).commit()
        } catch (error: Throwable) {
            Log.w(TAG, "cannot encrypt $name: ${error.message}")
            false
        }
    }

    @JvmStatic
    fun delete(name: String): Boolean = synchronized(lock) {
        val store = prefs ?: return false
        store.edit().remove(name).commit()
    }

    private fun getOrCreateKey(): SecretKey {
        val keyStore = KeyStore.getInstance(KEYSTORE).apply { load(null) }
        val existing = keyStore.getKey(KEY_ALIAS, null)
        if (existing is SecretKey) return existing
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
        val spec =
            KeyGenParameterSpec.Builder(
                KEY_ALIAS,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .setRandomizedEncryptionRequired(true)
                .build()
        generator.init(spec)
        return generator.generateKey()
    }
}
