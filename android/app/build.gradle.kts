plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

fun workspaceVersion(): String {
    val cargoToml = rootProject.projectDir.parentFile.resolve("Cargo.toml")
    val lines = cargoToml.readLines()
    val start = lines.indexOfFirst { it.trim() == "[workspace.package]" }
    require(start >= 0) { "${cargoToml.path} has no [workspace.package] section" }
    val line = lines.asSequence()
        .drop(start + 1)
        .takeWhile { !it.trim().startsWith("[") }
        .firstOrNull { it.trimStart().startsWith("version") }
        ?: error("${cargoToml.path} [workspace.package] has no version")
    val match = Regex("^version\\s*=\\s*\"([^\"]+)\"\\s*(?:#.*)?$").find(line.trim())
        ?: error("Invalid workspace version line in ${cargoToml.path}: $line")
    return match.groupValues[1]
}

val workspaceVersionName = workspaceVersion()

val releaseSigningValues = listOf(
    System.getenv("ANDROID_KEYSTORE_PATH"),
    System.getenv("ANDROID_KEYSTORE_PASSWORD"),
    System.getenv("ANDROID_KEY_ALIAS"),
    System.getenv("ANDROID_KEY_PASSWORD"),
)
val releaseSigningRequested = releaseSigningValues.any { !it.isNullOrBlank() }
require(!releaseSigningRequested || releaseSigningValues.all { !it.isNullOrBlank() }) {
    "Android release signing requires ANDROID_KEYSTORE_PATH, ANDROID_KEYSTORE_PASSWORD, " +
        "ANDROID_KEY_ALIAS and ANDROID_KEY_PASSWORD together"
}
val releaseKeystoreFile = System.getenv("ANDROID_KEYSTORE_PATH")
    ?.takeIf { it.isNotBlank() }
    ?.let(::File)
val hasReleaseSigning = releaseSigningRequested && releaseKeystoreFile?.isFile == true
if (releaseSigningRequested) {
    require(releaseKeystoreFile?.isFile == true) {
        "Android release keystore not found: $releaseKeystoreFile"
    }
}

android {
    namespace = "com.soundcloud.desktop.android"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.soundcloud.desktop.android"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = workspaceVersionName
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildFeatures {
        buildConfig = true
    }

    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = releaseKeystoreFile
                storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("ANDROID_KEY_ALIAS")
                keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    sourceSets["main"].jniLibs.srcDirs("src/main/jniLibs")

    splits {
        abi {
            isEnable = true
            reset()
            include("arm64-v8a", "x86_64")
            isUniversalApk = false
        }
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}

dependencies {
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    androidTestImplementation("androidx.test:core:1.6.1")
    androidTestImplementation("androidx.test:runner:1.6.2")
}

val nativeAbiTriples = mapOf(
    "arm64-v8a" to "aarch64-linux-android",
    "x86_64" to "x86_64-linux-android",
)

val syncNativeRuntimeLibs by tasks.registering {
    group = "build"
    description = "Copies native runtime libraries required by the Android host into jniLibs"
    doLast {
        val ndkHome = System.getenv("ANDROID_NDK_HOME")?.let(::File)
            ?: System.getenv("ANDROID_HOME")?.let { File(it, "ndk/27.2.12479018") }
            ?: error("ANDROID_NDK_HOME or ANDROID_HOME must point to an Android NDK")
        val clangRoot = File(ndkHome, "toolchains/llvm/prebuilt")
            .listFiles()
            ?.firstOrNull { File(it, "sysroot").isDirectory }
            ?: error("No LLVM toolchain found in $ndkHome")
        val jniRoot = projectDir.resolve("src/main/jniLibs")
        for ((abi, triple) in nativeAbiTriples) {
            val dest = jniRoot.resolve(abi).apply { mkdirs() }
            val cxx = File(clangRoot, "sysroot/usr/lib/$triple/libc++_shared.so")
            check(cxx.isFile) { "Missing NDK C++ runtime: $cxx" }
            cxx.copyTo(dest.resolve("libc++_shared.so"), overwrite = true)
            // Android has no local model or microphone features; remove native
            // libraries left over from older builds.
            dest.resolve("libsherpa-onnx-c-api.so").delete()
            dest.resolve("libonnxruntime.so").delete()
        }
    }
}

tasks.named("preBuild") {
    dependsOn(syncNativeRuntimeLibs)
}
