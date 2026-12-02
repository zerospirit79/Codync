package com.zerospirit79.codync.tailnet

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.zerospirit79.codync.tailnet.core.ClientHub
import com.zerospirit79.codync.tailnet.core.Connection
import com.zerospirit79.codync.tailnet.ui.Background
import com.zerospirit79.codync.tailnet.ui.BotsScreen
import com.zerospirit79.codync.tailnet.ui.ChatScreen
import com.zerospirit79.codync.tailnet.ui.CodyncTheme
import com.zerospirit79.codync.tailnet.ui.ConnectScreen
import com.zerospirit79.codync.tailnet.ui.LoadingScreen

class MainActivity : ComponentActivity() {
    private lateinit var hub: ClientHub

    private val notifications = registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        hub = (application as CodyncApp).hub
        hub.restoreIfNeeded()
        if (hub.state.value.configured) TailnetService.start(this)

        setContent {
            val state by hub.state.collectAsStateWithLifecycle()
            CodyncTheme {
                BackHandler(enabled = state.selectedBotId != null) { hub.closeChat() }
                Box(Modifier.fillMaxSize().background(Background).safeDrawingPadding()) {
                    when {
                        state.selectedBotId != null -> ChatScreen(
                            state = state,
                            onBack = hub::closeChat,
                            onSend = { text, done -> hub.send(text, done) },
                            onStop = hub::stopBot,
                            onDismissError = hub::clearError,
                        )

                        state.bots.isNotEmpty() -> BotsScreen(
                            state = state,
                            onOpen = hub::openChat,
                            onDisconnect = {
                                hub.disconnect()
                                TailnetService.stop(this@MainActivity)
                            },
                            onReconnect = hub::reconnectNow,
                            onForget = {
                                hub.forget()
                                TailnetService.stop(this@MainActivity)
                            },
                        )

                        state.connection == Connection.Connecting ||
                            state.connection == Connection.Reconnecting ||
                            state.connection == Connection.Connected ->
                            LoadingScreen(state)

                        else -> ConnectScreen(
                            state = state,
                            onConnect = { host, port, token ->
                                askForNotifications()
                                hub.connect(host, port, token)
                                TailnetService.start(this@MainActivity)
                            },
                            onDismissError = hub::clearError,
                        )
                    }
                }
            }
        }
    }

    private fun askForNotifications() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }
}
