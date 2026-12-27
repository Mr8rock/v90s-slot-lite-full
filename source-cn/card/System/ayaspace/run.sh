#!/bin/sh
set -eu
root=$1
shift
base="$root/System/ayaspace"
exec "$base/runtime/bin/java" -Xms8m -Xmx256m -XX:+UseSerialGC -Dfile.encoding=UTF-8 \
    --add-exports=java.base/sun.security.tools.keytool=ALL-UNNAMED \
    --add-exports=java.base/sun.security.x509=ALL-UNNAMED \
    -jar "$base/museum.jar" "$root/Config/ayaspace" "$@"
