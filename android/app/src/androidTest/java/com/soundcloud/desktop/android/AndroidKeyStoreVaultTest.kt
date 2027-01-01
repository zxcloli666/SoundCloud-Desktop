package com.soundcloud.desktop.android

import android.content.Context
import android.util.Base64
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class AndroidKeyStoreVaultTest {
    private val name = "scd-test-auth-session-token"
    private lateinit var context: Context
    private lateinit var prefs: android.content.SharedPreferences

    @Before
    fun setUp() {
        context = ApplicationProvider.getApplicationContext()
        AndroidKeyStoreVault.attach(context)
        prefs = context.getSharedPreferences("scd_keystore_vault", Context.MODE_PRIVATE)
        AndroidKeyStoreVault.delete(name)
    }

    @After
    fun tearDown() {
        AndroidKeyStoreVault.delete(name)
    }

    @Test
    fun savesEncryptedLoadsAndDeletes() {
        assertNull(AndroidKeyStoreVault.load(name))
        assertTrue(AndroidKeyStoreVault.save(name, "token-one"))

        val encoded = prefs.getString(name, null)
        assertNotNull(encoded)
        assertTrue(encoded!!.contains(":"))
        assertFalse(encoded.contains("token-one"))
        assertEquals("token-one", AndroidKeyStoreVault.load(name))

        assertTrue(AndroidKeyStoreVault.save(name, "token-two"))
        val rewritten = prefs.getString(name, null)
        assertNotNull(rewritten)
        assertNotEquals(encoded, rewritten)
        assertFalse(rewritten!!.contains("token-two"))
        assertEquals("token-two", AndroidKeyStoreVault.load(name))

        assertTrue(AndroidKeyStoreVault.delete(name))
        assertNull(AndroidKeyStoreVault.load(name))
        assertNull(prefs.getString(name, null))
    }

    @Test
    fun malformedAndTamperedEntriesAreRemovedOnLoad() {
        prefs.edit().putString(name, "missing-separator").commit()
        assertNull(AndroidKeyStoreVault.load(name))
        assertNull(prefs.getString(name, null))

        prefs.edit().putString(name, "@@@:@@@").commit()
        assertNull(AndroidKeyStoreVault.load(name))
        assertNull(prefs.getString(name, null))

        assertTrue(AndroidKeyStoreVault.save(name, "token-one"))
        val encoded = prefs.getString(name, null)!!
        val parts = encoded.split(":", limit = 2)
        val cipher = Base64.decode(parts[1], Base64.NO_WRAP)
        cipher[0] = (cipher[0].toInt() xor 0xFF).toByte()
        val tampered = parts[0] + ":" + Base64.encodeToString(cipher, Base64.NO_WRAP)
        prefs.edit().putString(name, tampered).commit()

        assertNull(AndroidKeyStoreVault.load(name))
        assertNull(prefs.getString(name, null))
    }
}
