package com.zerospirit79.codync.tailnet.core

import android.content.Context

class Settings(context: Context) {
    private val preferences = context.getSharedPreferences("tailnet", Context.MODE_PRIVATE)
    private val vault = TokenVault(context)

    var host: String
        get() = preferences.getString(HOST, "").orEmpty()
        set(value) = preferences.edit().putString(HOST, value).apply()

    var port: Int
        get() = preferences.getInt(PORT, DEFAULT_PORT)
        set(value) = preferences.edit().putInt(PORT, value).apply()

    val token: String?
        get() = vault.load()

    val tokenExists: Boolean
        get() = vault.exists()

    val configured: Boolean
        get() = host.isNotBlank() && tokenExists

    /** Saves the address and, when [token] is given, the token; returns whether it is stored. */
    fun save(host: String, port: Int, token: String?): Boolean {
        this.host = host
        this.port = port
        if (token != null) return vault.save(token)
        return this.token != null
    }

    fun clear() {
        preferences.edit().clear().apply()
        vault.clear()
    }

    private companion object {
        const val HOST = "host"
        const val PORT = "port"
        const val DEFAULT_PORT = 19223
    }
}

data class HostTarget(val host: String, val port: Int)

object HostAddress {
    val DEFAULT_PORT = 19223

    /** Accepts `100.x.y.z`, `100.x.y.z:19223`, `http://host:port` and a trailing path. */
    fun parse(input: String, portInput: String): Result<HostTarget> {
        var value = input.trim()
        if (value.isEmpty()) return Result.failure(IllegalArgumentException("Укажите адрес хоста"))
        if (value.startsWith("https://", ignoreCase = true)) {
            return Result.failure(
                IllegalArgumentException(
                    "HTTPS не поддерживается в MVP: Tailscale уже шифрует канал, подключайтесь по http://",
                ),
            )
        }
        if (value.startsWith("http://", ignoreCase = true)) value = value.substring(7)
        value = value.substringBefore('/').substringBefore('?')
        if (value.contains(' ')) return Result.failure(IllegalArgumentException("В адресе есть пробел"))
        var host = value
        var port = portInput.trim().ifEmpty { DEFAULT_PORT.toString() }.toIntOrNull()
            ?: return Result.failure(IllegalArgumentException("Порт должен быть числом"))
        val colon = value.lastIndexOf(':')
        if (colon > 0 && value.indexOf(':') == colon) {
            host = value.substring(0, colon)
            port = value.substring(colon + 1).toIntOrNull()
                ?: return Result.failure(IllegalArgumentException("Порт должен быть числом"))
        }
        if (host.isBlank()) return Result.failure(IllegalArgumentException("Укажите адрес хоста"))
        if (port !in 1..65535) return Result.failure(IllegalArgumentException("Порт вне диапазона"))
        return Result.success(HostTarget(host, port))
    }
}
