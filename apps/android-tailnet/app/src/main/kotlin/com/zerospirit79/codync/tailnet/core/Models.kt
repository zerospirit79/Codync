package com.zerospirit79.codync.tailnet.core

enum class Connection {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Failed,
}

data class Bot(
    val id: String,
    val name: String,
    val kind: String = "agent",
    val status: String = "idle",
    val activity: String = "",
    val lastMessage: String? = null,
    val lastAt: Long = 0,
    val unread: Int = 0,
    val waiting: Int = 0,
    val position: Int = 0,
    val lead: Boolean = false,
    val avatarColor: String = "",
)

data class ChatMessage(
    val id: String,
    val botId: String,
    val seq: Long,
    val kind: String,
    val text: String,
    val final: Boolean,
    val status: String?,
    val at: Long,
)

data class UiState(
    val host: String = "",
    val port: Int = 19223,
    val configured: Boolean = false,
    val tokenStored: Boolean = false,
    val hostName: String? = null,
    val hostVersion: String? = null,
    val connection: Connection = Connection.Disconnected,
    val detail: String = "",
    val bots: List<Bot> = emptyList(),
    val messages: Map<String, List<ChatMessage>> = emptyMap(),
    val selectedBotId: String? = null,
    val loadingChat: Boolean = false,
    val sending: Boolean = false,
    val error: String? = null,
    val rev: Long = 0,
    val lastEventAt: Long = 0,
)

fun Bot.statusLabel(): String = when (status) {
    "working" -> "работает"
    "needsInput" -> "нужен ответ"
    "error" -> "ошибка"
    else -> "на связи"
}

fun Connection.label(): String = when (this) {
    Connection.Connected -> "подключено"
    Connection.Connecting -> "подключаюсь…"
    Connection.Reconnecting -> "переподключаюсь…"
    Connection.Failed -> "нет связи"
    Connection.Disconnected -> "не подключено"
}
