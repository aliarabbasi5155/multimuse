plugins {
    id("com.android.application")
}

android {
    namespace = "com.multimuse.app"
    compileSdk = 36
    defaultConfig {
        applicationId = "com.multimuse.app"
        minSdk = 26
        targetSdk = 36
        versionCode = 6
        versionName = "0.2.4"
    }
    // The published app's own key (release.jks is never in git; .github/workflows/release.yml puts it here). Android only
    // updates an app signed with the same key, so losing it means every user must reinstall.
    val key = file("../release.jks")
    signingConfigs {
        if (key.exists()) create("release") {
            storeFile = key
            storePassword = System.getenv("ANDROID_KEY_PASSWORD")
            keyAlias = "multimuse"
            keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
        }
    }
    buildTypes {
        // Debug builds install beside the real app, with their own accounts.
        debug {
            applicationIdSuffix = ".dev"
            manifestPlaceholders["appLabel"] = "MultiMuse Dev"
        }
        release {
            manifestPlaceholders["appLabel"] = "MultiMuse"
            isMinifyEnabled = false
            signingConfig = signingConfigs.getByName(if (key.exists()) "release" else "debug")
        }
    }
}

dependencies {
    // Profile API: each account's cookies and storage in its own WebView profile.
    implementation("androidx.webkit:webkit:1.14.0")
}
