import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
    id("org.jetbrains.kotlin.plugin.serialization")
}

// Release signing material lives outside the repository, in
// ~/.codync-android-keystore. Point at another file with
// CODYNC_KEYSTORE_PROPERTIES or codync.keystore.properties in local.properties.
// Without the file a release build is assembled unsigned and says so.
val signingPropertiesFile: File? = run {
    val localProperties = Properties().apply {
        val file = rootProject.projectDir.resolve("local.properties")
        if (file.isFile) file.inputStream().use { load(it) }
    }
    val configured = System.getenv("CODYNC_KEYSTORE_PROPERTIES")
        ?: localProperties.getProperty("codync.keystore.properties")
    listOfNotNull(
        configured?.let { rootProject.projectDir.resolve(it) },
        File(System.getProperty("user.home"), ".codync-android-keystore/keystore.properties"),
    ).firstOrNull { it.isFile }
}

val signingProperties = Properties().apply {
    signingPropertiesFile?.inputStream()?.use { load(it) }
}

android {
    namespace = "com.zerospirit79.codync.tailnet"
    compileSdk = 37
    ndkVersion = "29.0.14206865"

    defaultConfig {
        applicationId = "com.zerospirit79.codync.tailnet"
        minSdk = 26
        targetSdk = 37
        versionCode = 2
        versionName = "0.1.1"

        ndk {
            // Phones on the tailnet, and an x86_64 emulator for a local check.
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    externalNativeBuild {
        cmake {
            path = file("src/main/cpp/CMakeLists.txt")
            version = "3.22.1"
        }
    }

    buildFeatures {
        compose = true
    }

    signingConfigs {
        if (signingPropertiesFile != null) {
            create("release") {
                storeFile = rootProject.projectDir.resolve(signingProperties.getProperty("storeFile"))
                storePassword = signingProperties.getProperty("storePassword")
                keyAlias = signingProperties.getProperty("keyAlias")
                keyPassword = signingProperties.getProperty("keyPassword")
                storeType = signingProperties.getProperty("storeType") ?: "PKCS12"
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.findByName("release")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        resources.excludes += listOf("/META-INF/{AL2.0,LGPL2.1}")
    }
}

kotlin.compilerOptions.jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)

if (signingPropertiesFile == null) {
    logger.warn(
        "Release signing is not configured: no keystore.properties found (checked " +
            "CODYNC_KEYSTORE_PROPERTIES, codync.keystore.properties in local.properties, " +
            "~/.codync-android-keystore/keystore.properties); " +
            ":app:assembleRelease will produce an UNSIGNED apk.",
    )
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2026.09.00")
    implementation(composeBom)
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.12.2")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.10.0")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.10.2")
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.9.0")

    debugImplementation("androidx.compose.ui:ui-tooling")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.10.2")
}
