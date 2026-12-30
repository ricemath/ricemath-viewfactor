step "C library: parts list and pkg-config file of the C archive"
pkg_tmp="$(mktemp -d)"
python3 -I tools/make_sbom.py ricemath-viewfactor-capi "$pkg_tmp/capi.cdx.json"
test -s "$pkg_tmp/capi.cdx.json"
mkdir -p "$pkg_tmp/pkg/include" "$pkg_tmp/pkg/lib"
cp capi/include/*.h "$pkg_tmp/pkg/include/"
cp target/release/libricemath_viewfactor_capi.so "$pkg_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$pkg_tmp/pkg" ricemath_viewfactor_capi
PKG_CONFIG_PATH="$pkg_tmp/pkg/lib/pkgconfig" pkg-config --exists ricemath_viewfactor_capi
cc -std=c99 capi/examples/example.c $(PKG_CONFIG_PATH="$pkg_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_viewfactor_capi) -o "$pkg_tmp/example"
LD_LIBRARY_PATH="$pkg_tmp/pkg/lib" "$pkg_tmp/example" > "$pkg_tmp/example.out"
diff -u target/capi/example.expected "$pkg_tmp/example.out"
