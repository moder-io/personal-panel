#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
sdk=${ANDROID_HOME:?Set ANDROID_HOME}
tools="$sdk/build-tools/35.0.0"
api="$sdk/platforms/android-35/android.jar"
mkdir -p target
out=$(mktemp -d target/android.XXXXXXXX)
mkdir -p "$out"/{classes,res/drawable-nodpi}
cp icons/256x256.png "$out/res/drawable-nodpi/icon.png"
version=$(node -p "require('./package.json').version")
IFS=. read -r major minor patch <<< "$version"
code=$((major*1000000+minor*1000+patch))
"$tools/aapt2" compile --dir "$out/res" -o "$out/resources.zip"
"$tools/aapt2" link -I "$api" --manifest android/AndroidManifest.xml \
  --version-code "$code" --version-name "$version" -o "$out/panel.apk" "$out/resources.zip"
java com.sun.tools.javac.Main -encoding UTF-8 -source 8 -target 8 -Xlint:-options \
  -bootclasspath "$api:$tools/core-lambda-stubs.jar" -d "$out/classes" android/src/*.java
"$tools/d8" --min-api 26 --lib "$api" --output "$out" "$out"/classes/io/moder/personalpanel/*.class
(cd "$out" && zip -q panel.apk classes.dex)
"$tools/zipalign" -f 4 "$out/panel.apk" "$out/aligned.apk"
if [[ -n ${PANEL_KEYSTORE:-} ]]; then
  "$tools/apksigner" sign --ks "$PANEL_KEYSTORE" --ks-pass env:PANEL_PASSWORD \
    --out "$out/signed.apk" "$out/aligned.apk"
  "$tools/apksigner" verify --print-certs "$out/signed.apk"
  mv "$out/signed.apk" target/personal-panel-android.apk
else
  mv "$out/aligned.apk" target/personal-panel-unsigned.apk
fi
