#!/usr/bin/env bash
# Offline jar checks, also used for the combined release jar on each real runner.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/java/classes target/java/test target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/classes $(find java/src/main/java -name '*.java')
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test $(find java/src/test/java -name '*.java')
if [ "$#" -eq 0 ]; then
  platform=$(java -cp target/java/test:target/java/classes com.ricemath.paraxial.PackagingTest platform)
  case "$platform" in
    linux-*) file=libricemath_paraxial_capi.so ;;
    macos-*) file=libricemath_paraxial_capi.dylib ;;
    windows-*) file=ricemath_paraxial_capi.dll ;;
    *) echo "Unsupported build platform: $platform" >&2; exit 1 ;;
  esac
  mkdir -p "target/java/resources/native/$platform"
  cp "target/release/$file" "target/java/resources/native/$platform/"
  mkdir -p target/java/resources/META-INF
  cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/resources/META-INF/
  jar_tool=$(dirname "$(readlink -f "$(command -v javac)")")/jar
  "$jar_tool" --create --file target/java/ricemath-paraxial.jar -C target/java/classes . -C target/java/resources .
  jar_file=target/java/ricemath-paraxial.jar
else
  jar_file=$1
fi
separator=:
if [[ "${RUNNER_OS:-}" == Windows || "${OS:-}" == Windows_NT ]]; then separator=';'; fi
classpath="$jar_file${separator}target/java/test"
unset RICEMATH_PARAXIAL_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS _JAVA_OPTIONS JDK_JAVA_OPTIONS
java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$classpath" com.ricemath.paraxial.ReplayTest
java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$classpath" com.ricemath.paraxial.LoaderTest
java -cp "$classpath" com.ricemath.paraxial.PackagingTest
javadoc --release 22 -Xdoclint:all -Xwerror -quiet -d target/java/doc -sourcepath java/src/main/java com.ricemath.paraxial
