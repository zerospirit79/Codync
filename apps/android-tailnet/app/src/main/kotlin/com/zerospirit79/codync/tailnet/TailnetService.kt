package com.zerospirit79.codync.tailnet

import android.app.Notification
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.drawable.Icon
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.os.IBinder
import com.zerospirit79.codync.tailnet.core.ClientHub
import com.zerospirit79.codync.tailnet.core.Connection
import com.zerospirit79.codync.tailnet.core.UiState
import com.zerospirit79.codync.tailnet.core.label
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch

/**
 * Keeps the process (and with it the C++ event stream) alive while the app is in
 * the background. The socket and its reconnect loop live in the core; this
 * service adds the foreground notification and restarts the stream when Android
 * reports that the network is back after Tailscale was down.
 */
class TailnetService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private lateinit var hub: ClientHub
    private lateinit var connectivity: ConnectivityManager
    private var foreground = false

    private val networkCallback = object : ConnectivityManager.NetworkCallback() {
        override fun onAvailable(network: Network) {
            hub.reconnectNow()
        }
    }

    override fun onCreate() {
        super.onCreate()
        hub = (application as CodyncApp).hub
        connectivity = getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
        connectivity.registerDefaultNetworkCallback(networkCallback)
        scope.launch {
            hub.state.collect { state ->
                if (foreground) notify(state)
            }
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_DISCONNECT) {
            hub.disconnect()
            stopSelf()
            return START_NOT_STICKY
        }
        startInForeground()
        hub.restoreIfNeeded()
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        runCatching { connectivity.unregisterNetworkCallback(networkCallback) }
        scope.cancel()
        super.onDestroy()
    }

    private fun startInForeground() {
        val notification = notification(hub.state.value)
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                startForeground(NOTIFICATION_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
            } else {
                startForeground(NOTIFICATION_ID, notification)
            }
            foreground = true
        } catch (_: Exception) {
            // Android 12+ may refuse a foreground start from the background; the
            // next explicit connect from the app starts it again.
            stopSelf()
        }
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        // Android 15 limits dataSync services to six hours; the stream resumes
        // the next time the app is opened.
        stopSelf()
    }

    private fun notify(state: UiState) {
        val manager = getSystemService(Context.NOTIFICATION_SERVICE) as android.app.NotificationManager
        manager.notify(NOTIFICATION_ID, notification(state))
    }

    private fun notification(state: UiState): Notification {
        val open = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val disconnect = PendingIntent.getService(
            this,
            1,
            Intent(this, TailnetService::class.java).setAction(ACTION_DISCONNECT),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val text = when (state.connection) {
            Connection.Connected -> "Подключено: ${state.hostName ?: state.host}"
            Connection.Failed -> "Нет связи с ${state.host.ifBlank { "компьютером" }}, повторяю"
            else -> "${state.connection.label()}: ${state.host}"
        }
        return Notification.Builder(this, CodyncApp.CONNECTION_CHANNEL)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentTitle("Codync Tailnet")
            .setContentText(text)
            .setContentIntent(open)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setCategory(Notification.CATEGORY_SERVICE)
            .addAction(
                Notification.Action.Builder(
                    Icon.createWithResource(this, R.drawable.ic_notification),
                    "Отключиться",
                    disconnect,
                ).build(),
            )
            .build()
    }

    companion object {
        private const val NOTIFICATION_ID = 41
        const val ACTION_CONNECT = "com.zerospirit79.codync.tailnet.CONNECT"
        const val ACTION_DISCONNECT = "com.zerospirit79.codync.tailnet.DISCONNECT"

        fun start(context: Context) {
            val intent = Intent(context, TailnetService::class.java).setAction(ACTION_CONNECT)
            context.startForegroundService(intent)
        }

        fun stop(context: Context) {
            context.stopService(Intent(context, TailnetService::class.java))
        }
    }
}
