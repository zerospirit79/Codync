package com.zerospirit79.codync.tailnet.core

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.longOrNull

val wireJson = Json {
    ignoreUnknownKeys = true
    isLenient = true
    explicitNulls = false
}

fun JsonObject.text(key: String): String? = (this[key] as? JsonPrimitive)?.contentOrNull

fun JsonObject.number(key: String): Long? = (this[key] as? JsonPrimitive)?.longOrNull

fun JsonObject.flag(key: String): Boolean = (this[key] as? JsonPrimitive)?.booleanOrNull ?: false

fun JsonObject.child(key: String): JsonObject? = this[key] as? JsonObject

fun JsonObject.items(key: String): JsonArray? = this[key] as? JsonArray
