import groovy.json.JsonSlurper
import java.io.FileInputStream
import java.util.Properties

plugins {
    id("com.android.application")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "com.bismicomplex.bismi_staff"
    // androidx.core 1.19 requires 37; targetSdk stays lower (below).
    compileSdk = 37
    // The NDK on the build machine; Flutter's default (28) does not auto-install.
    ndkVersion = "30.0.16248370"

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
        // Needed by flutter_local_notifications.
        isCoreLibraryDesugaringEnabled = true
    }

    defaultConfig {
        applicationId = "com.bismicomplex.bismi_staff"
        minSdk = flutter.minSdkVersion
        // Below 37 on purpose: 37 adds a runtime local-network permission dialog.
        targetSdk = 36
        // Uses the version code from pubspec.yaml. When using split APKs, 1000 * ABI_VERSION
        // is added automatically by Flutter. (https://developer.android.com/studio/build/configure-apk-splits#configure-APK-versions)
        // You can force using the value of versionCode by specifying the `-P force-version-code-ignoring-abi=true`
        // flag during build.
        versionCode = flutter.versionCode
        versionName = flutter.versionName

        // Firebase initializes itself from these strings; no file = push off.
        val firebase = file("google-services.json")
        if (firebase.exists()) {
            val root = JsonSlurper().parse(firebase) as Map<*, *>
            val project = root["project_info"] as Map<*, *>
            val client = (root["client"] as List<*>).map { it as Map<*, *> }.firstOrNull {
                val info = (it["client_info"] as Map<*, *>)["android_client_info"] as Map<*, *>
                info["package_name"] == "com.bismicomplex.bismi_staff"
            } ?: error("google-services.json has no app com.bismicomplex.bismi_staff")
            val info = client["client_info"] as Map<*, *>
            val apiKey = (client["api_key"] as List<*>).first() as Map<*, *>
            resValue("string", "project_id", project["project_id"].toString())
            resValue("string", "gcm_defaultSenderId", project["project_number"].toString())
            resValue("string", "google_app_id", info["mobilesdk_app_id"].toString())
            resValue("string", "google_api_key", apiKey["current_key"].toString())
        }
    }

    buildFeatures {
        resValues = true
    }

    signingConfigs {
        create("release") {
            val keystorePropertiesFile = rootProject.file("key.properties")
            if (keystorePropertiesFile.exists()) {
                val keystoreProperties = Properties()
                keystoreProperties.load(FileInputStream(keystorePropertiesFile))
                storeFile = file(keystoreProperties["storeFile"] as String)
                storePassword = keystoreProperties["storePassword"] as String
                keyAlias = keystoreProperties["keyAlias"] as String
                keyPassword = keystoreProperties["keyPassword"] as String
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.getByName("release")
            // No R8: the call path (callkit, background service, Firebase)
            // finds classes and resources by name, so a release build must run
            // the same code as the debug build it was tested with.
            isMinifyEnabled = false
            isShrinkResources = false
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}

dependencies {
    coreLibraryDesugaring("com.android.tools:desugar_jdk_libs:2.1.4")
}
