package com.zerospirit79.codync.tailnet.ui

import android.content.Context
import android.text.format.DateFormat
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import com.zerospirit79.codync.tailnet.core.Bot
import java.util.Date

@Composable
fun StatusDot(color: Color, size: Int = 8) {
    androidx.compose.foundation.layout.Box(
        Modifier.size(size.dp).clip(CircleShape).background(color),
    )
}

fun statusColor(bot: Bot): Color = when (bot.status) {
    "working" -> Good
    "needsInput" -> Warning
    "error" -> Bad
    else -> TextMuted
}

@Composable
fun rememberTimeFormat(): java.text.DateFormat {
    val context = androidx.compose.ui.platform.LocalContext.current
    return remember(context) { DateFormat.getTimeFormat(context) }
}

fun formatTime(format: java.text.DateFormat, at: Long): String =
    if (at <= 0) "" else format.format(Date(at))

fun firstLetter(name: String): String = name.trim().take(1).uppercase().ifEmpty { "?" }

fun clipboardText(context: Context): String? {
    val manager = context.getSystemService(android.content.ClipboardManager::class.java) ?: return null
    val clip = manager.primaryClip ?: return null
    if (clip.itemCount == 0) return null
    return clip.getItemAt(0).coerceToText(context)?.toString()?.trim()?.takeIf { it.isNotEmpty() }
}
