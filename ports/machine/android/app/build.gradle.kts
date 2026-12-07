import org.jetbrains.kotlin.gradle.dsl.JvmTarget

// PianoMachine's Android shell: one module, two apps. Cargo builds the native side and this only
// packages it (no externalNativeBuild); see docs/architecture/android.md. Adapted from
// KaraokeMachine's ports/machine/android/app/build.gradle, in Kotlin DSL.
//
// **SDL's Java (src/main/java/org/libsdl/app) and proguard-rules.pro are SDL 3.4.22's, verbatim**:
// the `sdl3-src` crate in Cargo.lock, from its SDL/android-project. Never edit them; when that crate
// moves, copy them again from the new one, since the Java must match the libSDL3.so built with it.

plugins {
    alias(libs.plugins.android.application)
}

// **The version is Cargo.toml's**, handed down as `-PappVersion` by
// tools/port/machine/android/apk.sh, as the iOS build hands `PM_VERSION` to xcodegen: no copy here to
// fall behind. 1.8.0 (or 1.8.0-rc.1) is code 10800.
val appVersion: String = providers.gradleProperty("appVersion").orNull
    ?: throw GradleException(
        "appVersion is not set. It is Cargo.toml's workspace version, which " +
            "tools/port/machine/android/apk.sh passes (task build:android:pocket); by hand, " +
            "add -PappVersion=X.Y.Z.",
    )
val appVersionCode: Int = Regex("""(\d+)\.(\d+)\.(\d+)(-.*)?""").matchEntire(appVersion)
    ?.destructured
    ?.let { (major, minor, patch) -> major.toInt() * 10_000 + minor.toInt() * 100 + patch.toInt() }
    ?.coerceAtLeast(1)
    ?: throw GradleException("appVersion is \"$appVersion\", not a version such as 1.8.0.")

// **The release key, from the environment**, as KaraokeMachine's `KM_ANDROID_KEYSTORE`:
// `PM_ANDROID_KEYSTORE` names the keystore, `PM_ANDROID_KEYSTORE_PASSWORD` opens it,
// `PM_ANDROID_KEY_ALIAS` names the key in it, and `PM_ANDROID_KEY_PASSWORD` opens the key (the
// keystore's password when unset). Absent the keystore, the debug key signs the release build: a
// fresh clone, another machine and a pull request's CI hold no key, and an unsigned APK does not
// install. **Named but missing, or named without its password or alias, is an error**: a command
// that asked for a signed APK and quietly made a debug-signed one would hand out an APK that
// installs over nothing. The release workflow sets the same variables from its secrets.
val releaseKeystore: String? = System.getenv("PM_ANDROID_KEYSTORE")?.takeIf { it.isNotBlank() }
val releaseKey = releaseKeystore?.let { path ->
    if (!file(path).isFile) {
        throw GradleException("PM_ANDROID_KEYSTORE names a keystore that is not there: $path")
    }
    fun need(name: String) = System.getenv(name)?.takeIf { it.isNotEmpty() }
        ?: throw GradleException("PM_ANDROID_KEYSTORE is set, so $name must be too.")
    val storePassword = need("PM_ANDROID_KEYSTORE_PASSWORD")
    listOf(path, storePassword, need("PM_ANDROID_KEY_ALIAS"), System.getenv("PM_ANDROID_KEY_PASSWORD")?.takeIf { it.isNotEmpty() } ?: storePassword)
}

// Each flavor's native library, as `MainActivity` loads it and stage.sh stages it.
val appLibraries = mapOf("pocket" to "pm_pocket_android", "machine" to "pm_machine_android")

android {
    namespace = "com.rrgmc.pianomachine"
    compileSdk = 36
    // **Pinned, and read by tools/port/ndk.sh**, so cargo compiles with the NDK Gradle strips with.
    // Keep it on one line in this form: ndk.sh finds it with sed.
    ndkVersion = "28.2.13676358"

    defaultConfig {
        // **29, as `ANDROID_PLATFORM` in tools/port/ndk.sh**: midir's AMidi starts at 29, and the
        // libraries are linked against that level.
        minSdk = 29
        // 35, not 36: from 36 Android ignores a fixed orientation on large screens, and the full app
        // is landscape only. 35 already draws edge to edge, which the Rust side lays out for.
        targetSdk = 35
        versionCode = appVersionCode
        versionName = appVersion
    }

    // **Two apps from one project, and `src/main` is what they share**: SDL's Java, the activity and
    // the font. Each flavor's `jniLibs` holds its own app's library and SDL's two, so an APK never
    // carries the other app.
    flavorDimensions += "app"
    productFlavors {
        create("pocket") {
            dimension = "app"
            // The iPhone app's bundle identifier.
            applicationIdSuffix = ".pocket"
            buildConfigField("String", "APP_LIBRARY", "\"${appLibraries.getValue("pocket")}\"")
        }
        create("machine") {
            dimension = "app"
            // The iPad app's bundle identifier, which is the namespace.
            buildConfigField("String", "APP_LIBRARY", "\"${appLibraries.getValue("machine")}\"")
        }
    }

    signingConfigs {
        if (releaseKey != null) {
            create("release") {
                val (path, storePass, alias, keyPass) = releaseKey
                storeFile = file(path)
                storePassword = storePass
                keyAlias = alias
                keyPassword = keyPass
                // v2 for Android 7 to 8, v3 for key rotation later; v1 is for systems below minSdk.
                enableV2Signing = true
                enableV3Signing = true
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            // The release key when PM_ANDROID_KEYSTORE names one, else the debug key (see above).
            // Release here means optimized native code and not debuggable.
            signingConfig = signingConfigs.getByName(if (releaseKey != null) "release" else "debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        buildConfig = true
    }

    lint {
        // The versions are pinned on purpose, and these checks look versions up online.
        disable += setOf("OldTargetApi", "GradleDependency", "AndroidGradlePluginVersion", "NewerVersionAvailable")
        warningsAsErrors = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

// **Fail early and readably** rather than package an APK with no native library in it, whose only
// symptom is an `UnsatisfiedLinkError` at launch, or with no font, which draws no text.
for ((flavor, library) in appLibraries) {
    val name = flavor.replaceFirstChar { it.uppercase() }
    val jniLibs = layout.projectDirectory.dir("src/$flavor/jniLibs").asFile
    val wanted = listOf("lib$library.so", "libSDL3.so", "libSDL3_ttf.so")
    val check = tasks.register("check${name}NativeLibs") {
        doLast {
            val abis = jniLibs.listFiles { file -> file.isDirectory }.orEmpty()
            val missing = abis.flatMap { abi -> wanted.filterNot { File(abi, it).isFile }.map { "${abi.name}/$it" } }
            if (abis.isEmpty() || missing.isNotEmpty()) {
                throw GradleException(
                    "the $flavor app's native libraries are not staged in $jniLibs" +
                        (if (missing.isEmpty()) "" else " (missing: ${missing.joinToString()})") +
                        ".\nBuild and stage them first: task build:android:native",
                )
            }
        }
    }
    tasks.configureEach {
        if (this.name.startsWith("merge$name") && this.name.endsWith("JniLibFolders")) {
            dependsOn(check)
        }
    }
}

// **Every build says which key signed it**, so a debug-signed release APK is never mistaken for one
// that installs over a release.
gradle.taskGraph.whenReady {
    if (allTasks.any { it.name.startsWith("assemble") && it.name.endsWith("Release") }) {
        logger.lifecycle(
            if (releaseKey != null) "release APKs: signed with the release key in $releaseKeystore"
            else "release APKs: signed with the DEBUG key (PM_ANDROID_KEYSTORE is not set)",
        )
    }
}

val assetManifest = layout.projectDirectory.file("src/main/assets/MANIFEST").asFile
val checkAssets = tasks.register("checkAssets") {
    doLast {
        if (!assetManifest.isFile) {
            throw GradleException(
                "no assets staged: $assetManifest is missing.\n" +
                    "Stage them first: tools/port/machine/android/assets.sh (task build:android does it)",
            )
        }
    }
}
tasks.configureEach {
    if (name.startsWith("merge") && name.endsWith("Assets") && !name.contains("Test")) {
        dependsOn(checkAssets)
    }
}
