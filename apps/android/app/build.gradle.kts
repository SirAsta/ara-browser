plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val shieldLists = rootProject.file("../../crates/ara-shield/lists")
val shieldHosts = layout.buildDirectory.file("generated/shield/shield/hosts.txt")
val generateShieldHosts = tasks.register("generateShieldHosts") {
    inputs.dir(shieldLists)
    outputs.file(shieldHosts)
    doLast {
        val target = shieldHosts.get().asFile
        target.parentFile.mkdirs()
        val hosts = sortedSetOf<String>()
        shieldLists.listFiles { file -> file.extension == "txt" }?.forEach { file ->
            file.forEachLine { line ->
                val match = Regex("^\\|\\|([a-z0-9][a-z0-9.-]*)\\^").find(line)
                if (match != null) hosts.add(match.groupValues[1].lowercase())
            }
        }
        target.writeText(hosts.joinToString("\n"))
    }
}

tasks.matching { it.name == "preBuild" }.configureEach {
    dependsOn(generateShieldHosts)
}

android {
    namespace = "app.ara.android"
    compileSdk = 35

    defaultConfig {
        applicationId = "app.ara.android"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
    }

    sourceSets["main"].assets.srcDir(layout.buildDirectory.dir("generated/shield"))

    packaging {
        resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
    }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2024.10.01"))
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-core")
}
