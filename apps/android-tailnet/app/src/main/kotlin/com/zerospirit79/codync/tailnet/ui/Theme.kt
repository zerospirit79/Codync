package com.zerospirit79.codync.tailnet.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

val Background = Color(0xFF0B0F14)
val Surface = Color(0xFF151B24)
val SurfaceHigh = Color(0xFF1D2531)
val Accent = Color(0xFF7AA7FF)
val TextPrimary = Color(0xFFE6EDF7)
val TextMuted = Color(0xFF8B98AB)
val Good = Color(0xFF4ADE80)
val Warning = Color(0xFFFBBF24)
val Bad = Color(0xFFF87171)

private val colors = darkColorScheme(
    primary = Accent,
    onPrimary = Color(0xFF08111F),
    secondary = Accent,
    background = Background,
    onBackground = TextPrimary,
    surface = Surface,
    onSurface = TextPrimary,
    surfaceVariant = SurfaceHigh,
    onSurfaceVariant = TextMuted,
    error = Bad,
    onError = Color(0xFF1B0505),
)

@Composable
fun CodyncTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = colors, content = content)
}
