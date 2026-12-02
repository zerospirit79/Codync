package com.zerospirit79.codync.tailnet.core

/**
 * JNI entry points of the C++ transport core. JSON crosses the boundary as UTF-8
 * bytes so emoji in messages survive; the core never sees the token in a log.
 */
object NativeCore {
    init {
        System.loadLibrary("codync_tailnet")
    }

    interface Callback {
        fun onEvent(json: ByteArray)

        /** [state] is one of [STATE_IDLE]…[STATE_ERROR]. */
        fun onState(state: Int, detail: String)
    }

    const val STATE_IDLE = 0
    const val STATE_CONNECTING = 1
    const val STATE_CONNECTED = 2
    const val STATE_RECONNECTING = 3
    const val STATE_ERROR = 4

    external fun nativeCreate(callback: Callback): Long

    external fun nativeConfigure(handle: Long, host: String, port: Int, token: String)

    external fun nativeCall(handle: Long, method: String, body: ByteArray): ByteArray

    external fun nativeStartEvents(handle: Long, since: Long)

    external fun nativeStopEvents(handle: Long)

    external fun nativeReconnect(handle: Long)

    external fun nativeState(handle: Long): Int

    external fun nativeDestroy(handle: Long)
}
