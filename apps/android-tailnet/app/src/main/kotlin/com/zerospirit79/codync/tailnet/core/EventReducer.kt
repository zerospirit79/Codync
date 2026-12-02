package com.zerospirit79.codync.tailnet.core

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonPrimitive

/**
 * Folds one host event into the screen state. Pure and free of Android types so
 * the wire format the C++ core forwards can be tested on the JVM.
 */
object EventReducer {
    const val MAX_MESSAGES_PER_BOT = 800

    fun apply(state: UiState, event: JsonObject): UiState {
        val rev = event.number("rev")
        val withRev = if (rev != null && rev > state.rev) state.copy(rev = rev) else state
        return when (event.text("type")) {
            "bot" -> {
                val json = event.child("bot") ?: return withRev.copy(lastEventAt = now())
                val bots = withRev.bots.filterNot { it.id == json.text("id") }
                withRev.copy(
                    bots = if (json.flag("deleted")) sort(bots) else sort(bots + bot(json)),
                    lastEventAt = now(),
                )
            }

            "entry" -> {
                val message = event.child("entry")?.let(::message) ?: return withRev.copy(lastEventAt = now())
                val current = withRev.messages[message.botId].orEmpty()
                val merged = (current.filterNot { it.id == message.id } + message)
                    .sortedWith(compareBy({ it.seq }, { it.at }))
                    .takeLast(MAX_MESSAGES_PER_BOT)
                withRev.copy(messages = withRev.messages + (message.botId to merged), lastEventAt = now())
            }

            "resync" -> withRev.copy(bots = emptyList(), messages = emptyMap(), rev = 0, lastEventAt = now())

            "name" -> withRev.copy(hostName = event.text("name") ?: withRev.hostName, lastEventAt = now())

            else -> withRev.copy(lastEventAt = now())
        }
    }

    fun bot(json: JsonObject): Bot = Bot(
        id = json.text("id").orEmpty(),
        name = json.text("name")?.takeIf { it.isNotBlank() } ?: "Бот",
        kind = json.text("kind") ?: "agent",
        status = json.text("status") ?: "idle",
        activity = json.text("activity").orEmpty(),
        lastMessage = json.text("lastMessage"),
        lastAt = json.number("lastAt") ?: 0,
        unread = (json.number("unread") ?: 0).toInt(),
        waiting = (json.number("waiting") ?: 0).toInt(),
        position = (json.number("position") ?: 0).toInt(),
        lead = json.flag("lead"),
        avatarColor = json.text("avatarColor").orEmpty(),
    )

    fun message(json: JsonObject): ChatMessage? {
        val id = json.text("id") ?: return null
        val botId = json.text("botId") ?: return null
        val kind = json.text("kind") ?: return null
        val data = json.child("data") ?: JsonObject(emptyMap())
        val text = data.text("text").orEmpty()
        if (text.isBlank()) return null
        val final = data["final"]?.jsonPrimitive?.content?.toBooleanStrictOrNull() ?: (kind != "agent")
        return ChatMessage(
            id = id,
            botId = botId,
            seq = json.number("seq") ?: 0,
            kind = kind,
            text = text,
            final = final,
            status = data.text("status"),
            at = json.number("createdAt") ?: 0,
        )
    }

    fun merge(state: UiState, botId: String, incoming: List<ChatMessage>): UiState {
        val current = state.messages[botId].orEmpty()
        val byId = (current + incoming).associateBy { it.id }
        val merged = byId.values
            .filter { it.botId == botId }
            .sortedWith(compareBy({ it.seq }, { it.at }))
            .takeLast(MAX_MESSAGES_PER_BOT)
        return state.copy(messages = state.messages + (botId to merged))
    }

    private fun sort(bots: List<Bot>): List<Bot> =
        bots.sortedWith(compareBy<Bot>({ it.position }, { it.name.lowercase() }))

    private fun now() = System.currentTimeMillis()
}
