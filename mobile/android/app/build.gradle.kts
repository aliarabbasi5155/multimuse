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
        versionCode = 5
        versionName = "0.2.3"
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
            signingConfig = signingConfigs.getByName("debug")
        }
    }
}

dependencies {
    // Profile API: each account's cookies and storage in its own WebView profile.
    implementation("androidx.webkit:webkit:1.14.0")
}
