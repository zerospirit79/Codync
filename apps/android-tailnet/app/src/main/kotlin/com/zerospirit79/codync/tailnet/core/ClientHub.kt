package com.zerospirit79.codync.tailnet.core

import android.content.Context
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put
import java.util.UUID

/**
 * The one place the app talks to the host: owns the C++ core, folds its events
 * into [state], and exposes the few calls the screens make. All sockets live in
 * C++; this class only marshals JSON and keeps the UI state.
 */
class ClientHub(context: Context) {
    private val settings = Settings(context)
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val restoring = java.util.concurrent.atomic.AtomicBoolean(false)

    private val _state = MutableStateFlow(
        UiState(
            host = settings.host,
            port = settings.port,
            configured = settings.configured,
            tokenStored = settings.tokenExists,
        ),
    )
    val state: StateFlow<UiState> = _state.asStateFlow()

    private val handle: Long = NativeCore.nativeCreate(object : NativeCore.Callback {
        override fun onEvent(json: ByteArray) = receiveEvent(json)

        override fun onState(state: Int, detail: String) = receiveState(state, detail)
    })

    fun connect(hostInput: String, portInput: String, tokenInput: String) {
        val target = HostAddress.parse(hostInput, portInput).getOrElse { error ->
            _state.update { it.copy(error = error.message ?: "Неверный адрес") }
            return
        }
        val typedToken = tokenInput.trim()
        _state.update {
            it.copy(
                host = target.host,
                port = target.port,
                connection = Connection.Connecting,
                detail = "",
                error = null,
            )
        }
        scope.launch {
            // Keystore work stays off the main thread.
            val token = typedToken.ifEmpty { settings.token }
            if (token.isNullOrBlank()) {
                _state.update {
                    it.copy(
                        connection = Connection.Failed,
                        configured = false,
                        error = "Укажите токен из ~/.codync/token на компьютере",
                    )
                }
                return@launch
            }
            val stored = settings.save(target.host, target.port, typedToken.ifEmpty { null })
            _state.update { it.copy(configured = true, tokenStored = stored) }
            beginSession(target, token)
        }
    }

    private suspend fun beginSession(target: HostTarget, token: String) {
        try {
            NativeCore.nativeConfigure(handle, target.host, target.port, token)
            val hello = call("hello", "{}")
            val body = wireJson.parseToJsonElement(hello).jsonObject
            _state.update {
                it.copy(
                    hostName = body.text("name") ?: it.hostName,
                    hostVersion = body.text("version") ?: it.hostVersion,
                    rev = body.number("rev") ?: it.rev,
                    error = null,
                )
            }
            NativeCore.nativeStartEvents(handle, 0)
        } catch (error: Exception) {
            _state.update {
                it.copy(
                    connection = Connection.Failed,
                    error = error.message ?: "Хост не ответил",
                )
            }
        }
    }

    /** Reconnects with the saved address when the app or the service starts. */
    fun restoreIfNeeded() {
        if (_state.value.connection != Connection.Disconnected) return
        if (settings.host.isBlank() || !settings.tokenExists) return
        if (!restoring.compareAndSet(false, true)) return
        scope.launch {
            try {
                val token = settings.token ?: return@launch
                if (_state.value.connection != Connection.Disconnected) return@launch
                _state.update {
                    it.copy(
                        host = settings.host,
                        port = settings.port,
                        configured = true,
                        tokenStored = true,
                        connection = Connection.Connecting,
                        error = null,
                    )
                }
                beginSession(HostTarget(settings.host, settings.port), token)
            } finally {
                restoring.set(false)
            }
        }
    }

    fun reconnectNow() {
        when (_state.value.connection) {
            Connection.Connected, Connection.Connecting, Connection.Reconnecting -> NativeCore.nativeReconnect(handle)
            Connection.Disconnected, Connection.Failed -> restoreIfNeeded()
        }
    }

    fun openChat(botId: String) {
        _state.update { it.copy(selectedBotId = botId, loadingChat = true, error = null) }
        scope.launch {
            try {
                call("markRead", buildJsonObject { put("botId", botId) }.toString())
            } catch (_: Exception) {
                // A read mark is best effort; the chat still opens.
            }
            try {
                val answer = wireJson.parseToJsonElement(
                    call("history", buildJsonObject { put("botId", botId); put("limit", 120) }.toString()),
                ).jsonObject
                val messages = answer.items("entries").orEmpty().mapNotNull { item ->
                    (item as? JsonObject)?.let(EventReducer::message)
                }
                _state.update { EventReducer.merge(it, botId, messages).copy(loadingChat = false) }
            } catch (error: Exception) {
                _state.update {
                    it.copy(loadingChat = false, error = error.message ?: "Не удалось загрузить историю")
                }
            }
        }
    }

    fun closeChat() {
        _state.update { it.copy(selectedBotId = null) }
    }

    fun send(text: String, done: (Boolean) -> Unit) {
        val current = _state.value
        val botId = current.selectedBotId ?: return done(false)
        val message = text.trim()
        if (message.isEmpty() || current.sending) return done(false)
        _state.update { it.copy(sending = true, error = null) }
        scope.launch {
            try {
                val answer = wireJson.parseToJsonElement(
                    call(
                        "send",
                        buildJsonObject {
                            put("botId", botId)
                            put("text", message)
                            put("clientNonce", UUID.randomUUID().toString())
                        }.toString(),
                    ),
                ).jsonObject
                val entry = answer.child("entry")?.let(EventReducer::message)
                _state.update {
                    val next = if (entry != null) EventReducer.merge(it, botId, listOf(entry)) else it
                    next.copy(sending = false)
                }
                done(true)
            } catch (error: Exception) {
                _state.update {
                    it.copy(sending = false, error = error.message ?: "Сообщение не отправлено")
                }
                done(false)
            }
        }
    }

    fun stopBot() {
        val botId = _state.value.selectedBotId ?: return
        scope.launch {
            try {
                call("stop", buildJsonObject { put("botId", botId) }.toString())
            } catch (error: Exception) {
                _state.update { it.copy(error = error.message ?: "Не удалось остановить бота") }
            }
        }
    }

    fun disconnect() {
        NativeCore.nativeStopEvents(handle)
        _state.update {
            it.copy(
                connection = Connection.Disconnected,
                bots = emptyList(),
                messages = emptyMap(),
                selectedBotId = null,
                sending = false,
                loadingChat = false,
                rev = 0,
                detail = "",
            )
        }
    }

    fun forget() {
        NativeCore.nativeStopEvents(handle)
        settings.clear()
        _state.value = UiState()
    }

    fun clearError() {
        _state.update { it.copy(error = null) }
    }

    private fun receiveEvent(json: ByteArray) {
        try {
            val event = wireJson.parseToJsonElement(String(json, Charsets.UTF_8)).jsonObject
            _state.update { EventReducer.apply(it, event) }
        } catch (_: Exception) {
            // A malformed event must not take the stream down.
        }
    }

    private fun receiveState(state: Int, detail: String) {
        val connection = when (state) {
            NativeCore.STATE_CONNECTING -> Connection.Connecting
            NativeCore.STATE_CONNECTED -> Connection.Connected
            NativeCore.STATE_RECONNECTING -> Connection.Reconnecting
            NativeCore.STATE_ERROR -> Connection.Failed
            else -> Connection.Disconnected
        }
        _state.update {
            when (connection) {
                Connection.Connected -> it.copy(connection = connection, detail = "", error = null)
                Connection.Disconnected ->
                    if (it.connection == Connection.Disconnected) it else it.copy(connection = connection, detail = "")
                else -> it.copy(connection = connection, detail = detail)
            }
        }
    }

    private fun call(method: String, body: String): String {
        val answer = NativeCore.nativeCall(handle, method, body.toByteArray(Charsets.UTF_8))
        return String(answer, Charsets.UTF_8)
    }
}
