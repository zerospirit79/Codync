package com.zerospirit79.codync.tailnet.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.zerospirit79.codync.tailnet.core.Bot
import com.zerospirit79.codync.tailnet.core.Connection
import com.zerospirit79.codync.tailnet.core.UiState
import com.zerospirit79.codync.tailnet.core.label
import com.zerospirit79.codync.tailnet.core.statusLabel

@Composable
fun BotsScreen(
    state: UiState,
    onOpen: (String) -> Unit,
    onDisconnect: () -> Unit,
    onReconnect: () -> Unit,
    onForget: () -> Unit,
) {
    var menu by remember { mutableStateOf(false) }
    val format = rememberTimeFormat()
    Column(Modifier.fillMaxSize()) {
        Row(
            Modifier.fillMaxWidth().padding(start = 20.dp, end = 8.dp, top = 14.dp, bottom = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text("Codync", color = TextPrimary, fontSize = 26.sp, fontWeight = FontWeight.SemiBold)
                Row(verticalAlignment = Alignment.CenterVertically) {
                    StatusDot(
                        when (state.connection) {
                            Connection.Connected -> Good
                            Connection.Failed -> Bad
                            else -> Warning
                        },
                    )
                    Spacer(Modifier.width(6.dp))
                    Text(
                        buildString {
                            append(state.hostName ?: state.host)
                            if (state.connection != Connection.Connected) append(" · ${state.connection.label()}")
                        },
                        color = TextMuted,
                        fontSize = 13.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            Box {
                TextButton(onClick = { menu = true }) { Text("⋯", color = TextMuted, fontSize = 22.sp) }
                DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                    DropdownMenuItem(
                        text = { Text("Переподключиться") },
                        onClick = { menu = false; onReconnect() },
                    )
                    DropdownMenuItem(
                        text = { Text("Отключиться") },
                        onClick = { menu = false; onDisconnect() },
                    )
                    DropdownMenuItem(
                        text = { Text("Забыть компьютер", color = Bad) },
                        onClick = { menu = false; onForget() },
                    )
                }
            }
        }

        if (state.connection == Connection.Reconnecting || state.connection == Connection.Failed) {
            Row(
                Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 6.dp)
                    .clip(RoundedCornerShape(12.dp)).background(Surface)
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                StatusDot(if (state.connection == Connection.Failed) Bad else Warning)
                Spacer(Modifier.width(8.dp))
                Text(
                    state.detail.ifBlank { state.connection.label() },
                    color = TextMuted,
                    fontSize = 12.sp,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        HorizontalDivider(color = Surface, thickness = 1.dp)
        LazyColumn(
            Modifier.fillMaxSize(),
            contentPadding = PaddingValues(vertical = 8.dp),
        ) {
            items(state.bots, key = { it.id }) { bot ->
                BotRow(
                    bot,
                    if (bot.lastAt > 0) format.format(java.util.Date(bot.lastAt)) else "",
                    onClick = { onOpen(bot.id) },
                )
                HorizontalDivider(
                    Modifier.padding(start = 76.dp),
                    color = Surface.copy(alpha = 0.7f),
                    thickness = 1.dp,
                )
            }
        }
    }
}

@Composable
private fun BotRow(bot: Bot, time: String, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().clickable(onClick = onClick).padding(horizontal = 20.dp, vertical = 13.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier.size(44.dp).clip(CircleShape).background(avatarColor(bot)),
            contentAlignment = Alignment.Center,
        ) {
            Text(firstLetter(bot.name), color = Color(0xFF08111F), fontWeight = FontWeight.Bold, fontSize = 18.sp)
        }
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    bot.name,
                    color = TextPrimary,
                    fontSize = 16.sp,
                    fontWeight = FontWeight.Medium,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                if (bot.unread > 0) {
                    Spacer(Modifier.width(8.dp))
                    Box(
                        Modifier.clip(CircleShape).background(Accent).padding(horizontal = 7.dp, vertical = 2.dp),
                    ) {
                        Text(bot.unread.toString(), color = Color(0xFF08111F), fontSize = 11.sp, fontWeight = FontWeight.Bold)
                    }
                }
            }
            Text(
                bot.lastMessage ?: bot.activity.ifBlank { bot.statusLabel() },
                color = TextMuted,
                fontSize = 13.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        Spacer(Modifier.width(10.dp))
        Column(horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(time, color = TextMuted, fontSize = 11.sp)
            Row(verticalAlignment = Alignment.CenterVertically) {
                StatusDot(statusColor(bot), 7)
                Spacer(Modifier.width(4.dp))
                Text(bot.statusLabel(), color = statusColor(bot), fontSize = 11.sp)
            }
        }
    }
}

private fun avatarColor(bot: Bot): Color = when (bot.avatarColor) {
    "red" -> Color(0xFFF87171)
    "orange" -> Color(0xFFFB923C)
    "yellow" -> Color(0xFFFACC15)
    "green" -> Color(0xFF4ADE80)
    "cyan" -> Color(0xFF22D3EE)
    "blue" -> Color(0xFF60A5FA)
    "violet" -> Color(0xFFA78BFA)
    "magenta" -> Color(0xFFE879F9)
    "brown" -> Color(0xFFD6A27A)
    "gray" -> Color(0xFF9CA3AF)
    else -> Accent
}
