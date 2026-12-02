package com.zerospirit79.codync.tailnet

import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import com.zerospirit79.codync.tailnet.core.ClientHub

class CodyncApp : Application() {
    lateinit var hub: ClientHub
        private set

    override fun onCreate() {
        super.onCreate()
        hub = ClientHub(this)
        val manager = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        manager.createNotificationChannel(
            NotificationChannel(
                CONNECTION_CHANNEL,
                "Соединение с компьютером",
                NotificationManager.IMPORTANCE_LOW,
            ).apply {
                description = "Держит поток событий открытым, пока приложение в фоне"
                setShowBadge(false)
            },
        )
    }

    companion object {
        const val CONNECTION_CHANNEL = "connection"
    }
}
