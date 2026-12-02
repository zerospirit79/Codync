package com.zerospirit79.codync.tailnet.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.zerospirit79.codync.tailnet.core.ChatMessage
import com.zerospirit79.codync.tailnet.core.Connection
import com.zerospirit79.codync.tailnet.core.UiState
import com.zerospirit79.codync.tailnet.core.label
import com.zerospirit79.codync.tailnet.core.statusLabel

@Composable
fun ChatScreen(
    state: UiState,
    onBack: () -> Unit,
    onSend: (text: String, done: (Boolean) -> Unit) -> Unit,
    onStop: () -> Unit,
    onDismissError: () -> Unit,
) {
    val botId = state.selectedBotId ?: return
    val bot = state.bots.firstOrNull { it.id == botId }
    val messages = state.messages[botId].orEmpty()
    val listState = rememberLazyListState()
    var text by remember { mutableStateOf("") }

    LaunchedEffect(messages.size, messages.lastOrNull()?.text) {
        if (messages.isNotEmpty()) listState.animateScrollToItem(messages.lastIndex)
    }

    Column(Modifier.fillMaxSize().imePadding()) {
        Row(
            Modifier.fillMaxWidth().padding(start = 4.dp, end = 10.dp, top = 8.dp, bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            TextButton(onClick = onBack) { Text("‹", color = TextPrimary, fontSize = 30.sp) }
            Column(Modifier.weight(1f)) {
                Text(
                    bot?.name ?: "Чат",
                    color = TextPrimary,
                    fontSize = 18.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (bot != null) {
                        StatusDot(statusColor(bot), 7)
                        Spacer(Modifier.width(5.dp))
                    }
                    Text(
                        bot?.statusLabel() ?: state.connection.label(),
                        color = if (bot != null) statusColor(bot) else TextMuted,
                        fontSize = 12.sp,
                    )
                }
            }
            if (bot?.status == "working") {
                TextButton(onClick = onStop) { Text("Стоп", color = Warning) }
            }
        }

        if (state.connection == Connection.Reconnecting || state.connection == Connection.Failed) {
            Row(
                Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 4.dp)
                    .background(Surface, RoundedCornerShape(10.dp)).padding(horizontal = 10.dp, vertical = 7.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                StatusDot(if (state.connection == Connection.Failed) Bad else Warning)
                Spacer(Modifier.width(7.dp))
                Text(state.detail.ifBlank { state.connection.label() }, color = TextMuted, fontSize = 12.sp)
            }
        }

        state.error?.let { error ->
            Card(
                colors = CardDefaults.cardColors(containerColor = Color(0xFF2A1618)),
                shape = RoundedCornerShape(12.dp),
                modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 4.dp),
            ) {
                Row(Modifier.padding(start = 12.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(error, color = Color(0xFFFFC9C9), fontSize = 12.sp, modifier = Modifier.weight(1f))
                    TextButton(onClick = onDismissError) { Text("Ок", color = Color(0xFFFFC9C9)) }
                }
            }
        }

        Box(Modifier.weight(1f).fillMaxWidth()) {
            if (state.loadingChat && messages.isEmpty()) {
                CircularProgressIndicator(
                    color = Accent,
                    modifier = Modifier.align(Alignment.Center).width(26.dp).height(26.dp),
                    strokeWidth = 2.dp,
                )
            }
            LazyColumn(
                state = listState,
                contentPadding = PaddingValues(horizontal = 14.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(7.dp),
                modifier = Modifier.fillMaxSize(),
            ) {
                items(messages, key = { it.id }) { message -> MessageBubble(message) }
            }
            if (messages.isEmpty() && !state.loadingChat) {
                Text(
                    "Сообщений пока нет",
                    color = TextMuted,
                    fontSize = 13.sp,
                    modifier = Modifier.align(Alignment.Center),
                )
            }
        }

        Row(
            Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.Bottom,
        ) {
            OutlinedTextField(
                value = text,
                onValueChange = { text = it },
                placeholder = { Text("Сообщение", color = TextMuted.copy(alpha = 0.7f)) },
                maxLines = 5,
                shape = RoundedCornerShape(16.dp),
                colors = fieldColors(),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
                keyboardActions = KeyboardActions(onSend = {
                    if (text.isNotBlank() && !state.sending) {
                        onSend(text) { ok -> if (ok) text = "" }
                    }
                }),
                modifier = Modifier.weight(1f),
            )
            Spacer(Modifier.width(8.dp))
            Button(
                onClick = { onSend(text) { ok -> if (ok) text = "" } },
                enabled = text.isNotBlank() && !state.sending,
                colors = ButtonDefaults.buttonColors(containerColor = Accent, contentColor = Color(0xFF08111F)),
                shape = RoundedCornerShape(16.dp),
                contentPadding = PaddingValues(horizontal = 18.dp, vertical = 16.dp),
            ) {
                if (state.sending) {
                    CircularProgressIndicator(color = Color(0xFF08111F), strokeWidth = 2.dp, modifier = Modifier.width(16.dp).height(16.dp))
                } else {
                    Text("→", fontSize = 20.sp, fontWeight = FontWeight.Bold)
                }
            }
        }
    }
}

@Composable
private fun MessageBubble(message: ChatMessage) {
    when (message.kind) {
        "notice" -> Text(
            message.text,
            color = TextMuted,
            fontSize = 12.sp,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 4.dp),
        )

        "user" -> Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            Box(
                Modifier.fillMaxWidth(0.86f).background(Accent.copy(alpha = 0.16f), RoundedCornerShape(16.dp))
                    .padding(horizontal = 13.dp, vertical = 9.dp),
            ) {
                SelectionContainer {
                    Text(message.text, color = TextPrimary, fontSize = 15.sp, lineHeight = 21.sp)
                }
            }
        }

        else -> Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Start) {
            Box(
                Modifier.fillMaxWidth(0.9f).background(Surface, RoundedCornerShape(16.dp))
                    .padding(horizontal = 13.dp, vertical = 9.dp),
            ) {
                SelectionContainer {
                    Text(
                        if (message.final) message.text else message.text + " …",
                        color = if (message.final) TextPrimary else TextMuted,
                        fontSize = 15.sp,
                        lineHeight = 21.sp,
                    )
                }
            }
        }
    }
}
