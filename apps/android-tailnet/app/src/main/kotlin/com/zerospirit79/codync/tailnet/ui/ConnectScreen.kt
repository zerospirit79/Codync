package com.zerospirit79.codync.tailnet.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.zerospirit79.codync.tailnet.core.Connection
import com.zerospirit79.codync.tailnet.core.UiState
import com.zerospirit79.codync.tailnet.core.label

@Composable
fun ConnectScreen(
    state: UiState,
    onConnect: (host: String, port: String, token: String) -> Unit,
    onDismissError: () -> Unit,
) {
    val context = LocalContext.current
    var host by remember(state.host) { mutableStateOf(state.host) }
    var port by remember(state.port) { mutableStateOf(state.port.toString()) }
    var token by remember { mutableStateOf("") }
    val busy = state.connection == Connection.Connecting ||
        state.connection == Connection.Reconnecting

    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(24.dp),
        verticalArrangement = Arrangement.Center,
    ) {
        Text("Codync", color = TextPrimary, fontSize = 34.sp, fontWeight = FontWeight.SemiBold)
        Text(
            "Клиент компьютера в вашем tailnet",
            color = TextMuted,
            fontSize = 15.sp,
            modifier = Modifier.padding(top = 4.dp, bottom = 28.dp),
        )

        Field(
            value = host,
            onValueChange = { host = it },
            label = "Адрес компьютера",
            hint = "100.x.y.z или имя в tailnet",
            keyboard = KeyboardType.Uri,
        )
        Spacer(Modifier.height(12.dp))
        Field(
            value = port,
            onValueChange = { port = it.filter(Char::isDigit) },
            label = "Порт",
            hint = "19223 (tailnet-bridge) или 19222",
            keyboard = KeyboardType.Number,
        )
        Spacer(Modifier.height(12.dp))
        Field(
            value = token,
            onValueChange = { token = it },
            label = "Токен",
            hint = if (state.tokenStored) "Сохранён — оставьте пустым" else "Из ~/.codync/token",
            keyboard = KeyboardType.Password,
            password = true,
            trailing = {
                TextButton(onClick = { clipboardText(context)?.let { token = it } }) {
                    Text("Вставить", color = Accent)
                }
            },
        )

        if (state.connection != Connection.Disconnected) {
            Text(
                state.connection.label(),
                color = if (state.connection == Connection.Failed) Bad else TextMuted,
                fontSize = 13.sp,
                modifier = Modifier.padding(top = 10.dp),
            )
        }

        state.error?.let { error ->
            Card(
                colors = CardDefaults.cardColors(containerColor = Color(0xFF2A1618)),
                shape = RoundedCornerShape(14.dp),
                modifier = Modifier.fillMaxWidth().padding(top = 14.dp),
            ) {
                Row(Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(error, color = Color(0xFFFFC9C9), fontSize = 13.sp, modifier = Modifier.weight(1f))
                    TextButton(onClick = onDismissError) { Text("Ок", color = Color(0xFFFFC9C9)) }
                }
            }
        }

        Button(
            onClick = { onConnect(host, port, token) },
            enabled = !busy && host.isNotBlank(),
            colors = ButtonDefaults.buttonColors(containerColor = Accent, contentColor = Color(0xFF08111F)),
            shape = RoundedCornerShape(14.dp),
            modifier = Modifier.fillMaxWidth().padding(top = 22.dp).height(50.dp),
        ) {
            Text(if (busy) "Подключаюсь…" else "Подключиться", fontWeight = FontWeight.SemiBold, fontSize = 16.sp)
        }

        Card(
            colors = CardDefaults.cardColors(containerColor = Surface),
            shape = RoundedCornerShape(16.dp),
            modifier = Modifier.fillMaxWidth().padding(top = 26.dp),
        ) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("Что нужно на компьютере", color = TextPrimary, fontWeight = FontWeight.Medium)
                Text(
                    "1. codync-host serve --port 19222\n" +
                        "2. tailnet-bridge.py — он слушает tailnet и передаёт запросы в localhost\n" +
                        "3. Телефон и компьютер в одном tailnet",
                    color = TextMuted,
                    fontSize = 13.sp,
                    lineHeight = 19.sp,
                    fontFamily = FontFamily.Monospace,
                )
                Text(
                    "Токен: cat ~/.codync/token. Он хранится на телефоне в Android Keystore.",
                    color = TextMuted,
                    fontSize = 13.sp,
                    lineHeight = 19.sp,
                )
            }
        }
    }
}

@Composable
private fun Field(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    hint: String,
    keyboard: KeyboardType,
    password: Boolean = false,
    trailing: (@Composable () -> Unit)? = null,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(label) },
        placeholder = { Text(hint, color = TextMuted.copy(alpha = 0.7f)) },
        singleLine = true,
        visualTransformation = if (password) PasswordVisualTransformation() else androidx.compose.ui.text.input.VisualTransformation.None,
        keyboardOptions = KeyboardOptions(keyboardType = keyboard),
        trailingIcon = trailing,
        shape = RoundedCornerShape(14.dp),
        colors = fieldColors(),
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
fun fieldColors() = OutlinedTextFieldDefaults.colors(
    focusedContainerColor = Surface,
    unfocusedContainerColor = Surface,
    focusedBorderColor = Accent,
    unfocusedBorderColor = SurfaceHigh,
    focusedTextColor = TextPrimary,
    unfocusedTextColor = TextPrimary,
    focusedLabelColor = Accent,
    unfocusedLabelColor = TextMuted,
    cursorColor = Accent,
)
