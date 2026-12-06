# FPS Profiles

Android app for choosing and copying the 90, 120, or 144 FPS frame-interpolation
profiles listed in [SKILL.md](SKILL.md), intended for Snapdragon 865 devices.

The app copies a `gamecube_frame_interpolation_key` value for manual use. It
does not modify games, device settings, refresh rate, or charging behavior.
Selecting a profile does not guarantee that a game can render at that FPS.

## Build

Requires JDK 17 and Android SDK Platform 36.

```sh
./gradlew assembleDebug
```

The debug APK is written to `app/build/outputs/apk/debug/app-debug.apk`.

For a local release build:

```sh
./gradlew assembleRelease
```

Without a signing keystore, Gradle produces an unsigned release APK. To produce
an installable release, provide a private keystore using the environment
variables `ANDROID_KEYSTORE_PATH`, `ANDROID_KEYSTORE_PASSWORD`,
`ANDROID_KEY_ALIAS`, and `ANDROID_KEY_PASSWORD`.

## GitHub Actions releases

Push a version tag such as `v1.0.0` to build the signed release APK and create
a GitHub Release. Configure these repository Actions secrets first:

- `ANDROID_KEYSTORE_BASE64`: base64-encoded keystore file
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

Pushes and pull requests also build and upload the debug APK as an Actions
artifact. Release signing credentials are only used by the version-tag workflow.