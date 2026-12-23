// Tango's APK, which build.sh makes once cargo has built the native library, handing over as Gradle properties:
//
//   tango.out                          target/android: jniLibs/, assets/, res/ (the icon); this build's own go in gradle/
//   tango.version, tango.versionCode   the version, and its number
//   tango.anypad                       anypad's android folder (its Kotlin), where cargo has that crate's source
//   tango.kickup, tango.tayne          kickup's and tayne's, likewise
//   tango.keystore, tango_keystorePassword, tango.keyAlias   the key it is signed with
plugins {
    id("com.android.application") version "9.5.0"
}

fun setting(name: String): String = providers.gradleProperty(name).orNull ?: error("build.sh gives -P$name")

val out = file(setting("tango.out"))

layout.buildDirectory.set(out.resolve("gradle"))

android {
    namespace = "net.n1gp.tango"
    compileSdk = 36

    defaultConfig {
        applicationId = "net.n1gp.tango"
        // Android 8 (the oldest whose AAudio cpal plays through).
        minSdk = 26
        targetSdk = 34
        versionName = setting("tango.version")
        versionCode = setting("tango.versionCode").toInt()
    }

    sourceSets["main"].apply {
        manifest.srcFile("AndroidManifest.xml")
        kotlin.srcDirs(file("kotlin"), file(setting("tango.anypad")), file(setting("tango.kickup")), file(setting("tango.tayne")))
        jniLibs.srcDir(out.resolve("jniLibs"))
        assets.srcDir(out.resolve("assets"))
        res.srcDirs(file("res"), out.resolve("res"))
    }

    signingConfigs {
        create("tango") {
            storeFile = file(setting("tango.keystore"))
            storePassword = setting("tango_keystorePassword")
            keyAlias = setting("tango.keyAlias")
            keyPassword = setting("tango_keystorePassword")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs["tango"]
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    // (build.sh has stripped the library: no NDK is needed here.)
    packaging {
        jniLibs {
            keepDebugSymbols += "**/*.so"
        }
    }

    lint {
        checkReleaseBuilds = false
    }
}

dependencies {
    // The activity (android-activity 0.6's C is GameActivity 4.4.0's, exactly) and what it is built on.
    implementation("androidx.games:games-activity:4.4.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
}
