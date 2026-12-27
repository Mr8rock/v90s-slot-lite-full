#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p build/classes
find src -name '*.java' | sort > build/sources.txt
javac -encoding UTF-8 -source 17 -target 17 --add-exports=java.base/sun.security.tools.keytool=ALL-UNNAMED --add-exports=java.base/sun.security.x509=ALL-UNNAMED -d build/classes @build/sources.txt
jar --create --file build/museum.jar --main-class com.slotbridge.saves.SlotMuseum -C build/classes .
