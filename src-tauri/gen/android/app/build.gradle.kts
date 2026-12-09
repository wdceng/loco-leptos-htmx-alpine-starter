import java.io.FileInputStream
import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

android {
    compileSdk = 37
    namespace = "com.example.app"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "com.example.app"
        minSdk = 35
        targetSdk = 37
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0")
    }
    // The release signed with the upload key for Google Play, Tauri's way
    // (v2.tauri.app/distribute/sign/android), only where keystore.properties
    // exists: the Mac that uploads (docs/development.md, The app). Elsewhere a
    // release build comes out unsigned, which Play refuses, and the debug
    // builds, the emulators' and a phone's on USB, never read it. The file and
    // the keystore stay out of the repo (gen/android/.gitignore). As an
    // islands app on this stack signs its own.
    val keystorePropertiesFile = rootProject.file("keystore.properties")
    if (keystorePropertiesFile.exists()) {
        val keystoreProperties = Properties()
        FileInputStream(keystorePropertiesFile).use { keystoreProperties.load(it) }
        signingConfigs {
            create("release") {
                keyAlias = keystoreProperties["keyAlias"] as String
                keyPassword = keystoreProperties["password"] as String
                storeFile = file(keystoreProperties["storeFile"] as String)
                storePassword = keystoreProperties["password"] as String
            }
        }
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {
                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            // The app lanes' release (src-tauri/app-for.sh,
            // E2E_APP_RELEASE=1): signed with the Mac's debug key, so the
            // emulator installs it, and the lane's site on plain http.
            val forTests = providers.environmentVariable("E2E_APP_RELEASE").orNull == "1"
            if (forTests) {
                signingConfig = signingConfigs.getByName("debug")
                manifestPlaceholders["usesCleartextTraffic"] = "true"
            } else {
                signingConfigs.findByName("release")?.let { signingConfig = it }
            }
            optimization {
               enable = true
            }
            proguardFiles(
                *fileTree(".") {
                  include("**/*.pro")
                  exclude("build/**")
                }.files.toTypedArray()
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
    buildFeatures {
        buildConfig = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.webkit:webkit:1.18.0")
    // ProtectionLayout and GradientProtection, the status bar's gradient
    // (MainActivity.kt), came in 1.16.0.
    implementation("androidx.core:core-ktx:1.19.1")
    implementation("androidx.appcompat:appcompat:1.8.0")
    implementation("androidx.activity:activity-ktx:1.13.0")
    implementation("com.google.android.material:material:1.14.0")
    implementation("androidx.lifecycle:lifecycle-process:2.11.1")
    // Tauri's template's JUnit and Espresso left out: the app has no
    // Kotlin tests of its own; its lanes test it (e2e/tests/app.rs).
}

apply(from = file("tauri.build.gradle.kts"))
