step "C library: parts list, pkg-config file and a program built with its flags"
cargo build --offline --locked $J --release -p ricemath-paraxial-capi
c_pkg_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-paraxial-capi "$c_pkg_tmp/parts.cdx.json"
test -s "$c_pkg_tmp/parts.cdx.json"
mkdir -p "$c_pkg_tmp/pkg/include" "$c_pkg_tmp/pkg/lib"
cp capi/include/*.h "$c_pkg_tmp/pkg/include/"
cp target/release/libricemath_paraxial_capi.so "$c_pkg_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$c_pkg_tmp/pkg" ricemath_paraxial_capi
c_pkg_flags=$(PKG_CONFIG_PATH="$c_pkg_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_paraxial_capi)
# shellcheck disable=SC2086
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $c_pkg_flags -o "$c_pkg_tmp/example"
LD_LIBRARY_PATH="$c_pkg_tmp/pkg/lib" "$c_pkg_tmp/example" > /dev/null
