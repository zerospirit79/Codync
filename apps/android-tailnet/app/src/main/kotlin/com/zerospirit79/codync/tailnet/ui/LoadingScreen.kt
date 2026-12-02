package com.zerospirit79.codync.tailnet.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.zerospirit79.codync.tailnet.core.Connection
import com.zerospirit79.codync.tailnet.core.UiState

@Composable
fun LoadingScreen(state: UiState) {
    Column(
        Modifier.fillMaxSize().padding(32.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        CircularProgressIndicator(color = Accent, strokeWidth = 2.5.dp, modifier = Modifier.width(30.dp).height(30.dp))
        Spacer(Modifier.height(16.dp))
        Text(
            when (state.connection) {
                Connection.Connected -> "Получаю список ботов…"
                Connection.Reconnecting -> "Переподключаюсь к ${state.host}…"
                else -> "Подключаюсь к ${state.host}…"
            },
            color = TextMuted,
            fontSize = 14.sp,
            textAlign = TextAlign.Center,
        )
        if (state.detail.isNotBlank()) {
            Spacer(Modifier.height(8.dp))
            Text(state.detail, color = TextMuted.copy(alpha = 0.7f), fontSize = 12.sp, textAlign = TextAlign.Center)
        }
    }
}
