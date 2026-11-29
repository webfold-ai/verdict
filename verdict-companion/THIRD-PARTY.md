# Third-party dependency licences: verdict-companion

From the committed `verdict-companion/Cargo.lock` (550 packages: 533 registry crates plus git packages). Licences were fetched from the crates.io API; the API rate-limited the lookup, so **153 of 533 registry crates are marked UNVERIFIED** and must be checked (run `cargo deny check licenses` with network access). Of the 380 resolved: no GPL-only or unknown licence; **`smartstring` is MPL-2.0+** (weak, file-level copyleft; flag); `self_cell` offers GPL-2.0-only only as an alternative to Apache-2.0; `r-efi` offers LGPL-2.1-or-later only as an alternative to MIT/Apache-2.0. Git packages: `webfold-ai` repositories (Apache-2.0 per their manifests; `telos` private; `transcode` has no licence field) plus two sources under the `Ptyktos` GitHub organisation (`relayfold`, `transport`) that must be re-pinned.

| crate | version | licence | source |
|---|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | crates.io |
| aes | 0.8.4 | MIT OR Apache-2.0 | crates.io |
| ahash | 0.8.12 | MIT OR Apache-2.0 | crates.io |
| aho-corasick | 1.1.5 | Unlicense OR MIT | crates.io |
| allocator-api2 | 0.2.21 | MIT OR Apache-2.0 | crates.io |
| android_system_properties | 0.1.6 | MIT OR Apache-2.0 | crates.io |
| anyhow | 1.0.104 | MIT OR Apache-2.0 | crates.io |
| ar_archive_writer | 0.5.5 | Apache-2.0 WITH LLVM-exception | crates.io |
| arc-swap | 1.9.5 | MIT OR Apache-2.0 | crates.io |
| arrayvec | 0.5.2 | MIT/Apache-2.0 | crates.io |
| arrayvec | 0.7.8 | MIT OR Apache-2.0 | crates.io |
| ascii | 1.1.0 | Apache-2.0 OR MIT | crates.io |
| ascii-canvas | 4.0.0 | Apache-2.0/MIT | crates.io |
| ast_node | 5.0.0 | Apache-2.0 | crates.io |
| asyncband | 0.8.0 | Apache-2.0 | crates.io |
| async-lock | 3.5.0 | Apache-2.0 OR MIT | crates.io |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | crates.io |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | crates.io |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | crates.io |
| aws-lc-rs | 1.19.0 | ISC AND (Apache-2.0 OR ISC) | crates.io |
| aws-lc-sys | 0.47.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | crates.io |
| base64 | 0.22.1 | MIT OR Apache-2.0 | crates.io |
| base64 | 0.23.1 | MIT OR Apache-2.0 | crates.io |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | crates.io |
| base64-simd | 0.8.0 | MIT | crates.io |
| better_scoped_tls | 1.0.1 | Apache-2.0 | crates.io |
| bindgen | 0.72.1 | BSD-3-Clause | crates.io |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | crates.io |
| bit-set | 0.8.0 | Apache-2.0 OR MIT | crates.io |
| bit-vec | 0.8.0 | Apache-2.0 OR MIT | crates.io |
| bitvec | 1.1.1 | MIT | crates.io |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | crates.io |
| block-buffer | 0.12.1 | MIT OR Apache-2.0 | crates.io |
| block-padding | 0.3.3 | MIT OR Apache-2.0 | crates.io |
| borrow-or-share | 0.2.4 | MIT-0 | crates.io |
| borsh | 1.8.1 | MIT OR Apache-2.0 | crates.io |
| borsh-derive | 1.8.1 | Apache-2.0 | crates.io |
| bs58 | 0.5.1 | MIT/Apache-2.0 | crates.io |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | crates.io |
| bytecount | 0.6.9 | Apache-2.0/MIT | crates.io |
| bytes | 1.12.2 | MIT | crates.io |
| bytes-str | 0.2.9 | Apache-2.0 | crates.io |
| castaway | 0.2.4 | MIT | crates.io |
| cbc | 0.1.2 | MIT OR Apache-2.0 | crates.io |
| cc | 1.11.3 | MIT OR Apache-2.0 | crates.io |
| cedar-policy | 4.15.0 | Apache-2.0 | crates.io |
| cedar-policy-core | 4.15.0 | Apache-2.0 | crates.io |
| cedar-policy-formatter | 4.15.0 | Apache-2.0 | crates.io |
| cexpr | 0.6.0 | Apache-2.0/MIT | crates.io |
| cfg_aliases | 0.2.2 | MIT | crates.io |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crates.io |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 | crates.io |
| chrono | 0.4.45 | MIT OR Apache-2.0 | crates.io |
| chrono-tz | 0.10.4 | MIT OR Apache-2.0 | crates.io |
| cipher | 0.4.4 | MIT OR Apache-2.0 | crates.io |
| clang-sys | 1.9.1 | Apache-2.0 | crates.io |
| cmake | 0.1.58 | MIT OR Apache-2.0 | crates.io |
| cmov | 0.5.4 | Apache-2.0 OR MIT | crates.io |
| combine | 4.6.9 | MIT | crates.io |
| compact_str | 0.7.1 | MIT | crates.io |
| constant_time_eq | 0.6.1 | CC0-1.0 OR MIT-0 OR Apache-2.0 | crates.io |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | crates.io |
| const-oid | 0.9.6 | Apache-2.0 OR MIT | crates.io |
| const-random | 0.1.18 | MIT OR Apache-2.0 | crates.io |
| const-random-macro | 0.1.16 | MIT OR Apache-2.0 | crates.io |
| convert_case | 0.8.0 | MIT | crates.io |
| core-foundation | 0.10.1 | MIT OR Apache-2.0 | crates.io |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | crates.io |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | crates.io |
| cpufeatures | 0.3.1 | MIT OR Apache-2.0 | crates.io |
| crc32fast | 1.5.5 | MIT OR Apache-2.0 | crates.io |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | crates.io |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | crates.io |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | crates.io |
| crunchy | 0.2.4 | MIT | crates.io |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | crates.io |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | crates.io |
| csv | 1.3.1 | Unlicense/MIT | crates.io |
| csv-core | 0.1.13 | Unlicense/MIT | crates.io |
| ctutils | 0.4.8 | Apache-2.0 OR MIT | crates.io |
| darling | 0.24.1 | MIT | crates.io |
| darling_core | 0.24.1 | MIT | crates.io |
| darling_macro | 0.24.1 | MIT | crates.io |
| data-encoding | 2.11.1 | MIT | crates.io |
| debugid | 0.8.0 | Apache-2.0 | crates.io |
| der | 0.7.10 | Apache-2.0 OR MIT | crates.io |
| deranged | 0.5.9 | MIT OR Apache-2.0 | crates.io |
| digest | 0.10.7 | MIT OR Apache-2.0 | crates.io |
| digest | 0.11.3 | MIT OR Apache-2.0 | crates.io |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | crates.io |
| dlv-list | 0.5.2 | MIT OR Apache-2.0 | crates.io |
| downcast-rs | 2.0.2 | MIT OR Apache-2.0 | crates.io |
| dragonbox_ecma | 0.1.12 | Apache-2.0 WITH LLVM-exception OR BSL-1.0 | crates.io |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | crates.io |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 | crates.io |
| educe | 0.8.2 | MIT | crates.io |
| either | 1.19.0 | MIT OR Apache-2.0 | crates.io |
| email_address | 0.2.10 | MIT OR Apache-2.0 | crates.io |
| ena | 0.14.4 | MIT OR Apache-2.0 | crates.io |
| enum-ordinalize | 4.4.2 | MIT | crates.io |
| enum-ordinalize-derive | 4.4.2 | MIT | crates.io |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | crates.io |
| errno | 0.3.15 | MIT OR Apache-2.0 | crates.io |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | crates.io |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | crates.io |
| fancy-regex | 0.19.2 | MIT | crates.io |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | crates.io |
| find-msvc-tools | 0.1.15 | MIT OR Apache-2.0 | crates.io |
| fixedbitset | 0.5.9 | MIT OR Apache-2.0 | crates.io |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | crates.io |
| fluent-uri | 0.4.1 | MIT | crates.io |
| fnv | 1.0.7 | Apache-2.0 / MIT | crates.io |
| foldhash | 0.1.5 | Zlib | crates.io |
| foldhash | 0.2.0 | Zlib | crates.io |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | crates.io |
| fraction | 0.15.4 | MIT OR Apache-2.0 | crates.io |
| from_variant | 3.0.0 | Apache-2.0 | crates.io |
| fs_extra | 1.3.0 | MIT | crates.io |
| funty | 2.0.0 | MIT | crates.io |
| futures | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| futures-timer | 3.0.4 | MIT/Apache-2.0 | crates.io |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| generator | 0.8.12 | MIT/Apache-2.0 | crates.io |
| generic-array | 0.14.7 | MIT | crates.io |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | crates.io |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | crates.io |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | crates.io |
| glob | 0.3.4 | MIT OR Apache-2.0 | crates.io |
| gloo-timers | 0.4.1 | MIT OR Apache-2.0 | crates.io |
| h2 | 0.4.20 | MIT | crates.io |
| hashbrown | 0.12.3 | MIT OR Apache-2.0 | crates.io |
| hashbrown | 0.14.5 | MIT OR Apache-2.0 | crates.io |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | crates.io |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | crates.io |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | crates.io |
| heck | 0.5.0 | MIT OR Apache-2.0 | crates.io |
| hermit-abi | 0.5.3 | MIT OR Apache-2.0 | crates.io |
| hex | 0.4.3 | MIT OR Apache-2.0 | crates.io |
| hipstr | 0.8.0 | MIT OR Apache-2.0 | crates.io |
| hmac | 0.12.1 | MIT OR Apache-2.0 | crates.io |
| hmac | 0.13.0 | MIT OR Apache-2.0 | crates.io |
| hstr | 3.0.6 | Apache-2.0 | crates.io |
| http | 1.5.0 | MIT OR Apache-2.0 | crates.io |
| httparse | 1.10.1 | MIT OR Apache-2.0 | crates.io |
| http-body | 1.1.0 | MIT | crates.io |
| http-body-util | 0.1.5 | MIT | crates.io |
| humantime | 2.4.0 | MIT OR Apache-2.0 | crates.io |
| hybrid-array | 0.4.15 | MIT OR Apache-2.0 | crates.io |
| hyper | 1.12.0 | MIT | crates.io |
| hyper-rustls | 0.27.10 | Apache-2.0 OR ISC OR MIT | crates.io |
| hyper-util | 0.1.21 | MIT | crates.io |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 | crates.io |
| iana-time-zone-haiku | 0.1.2 | MIT OR Apache-2.0 | crates.io |
| icu_collections | 2.4.0 | Unicode-3.0 | crates.io |
| icu_locale_core | 2.4.0 | Unicode-3.0 | crates.io |
| icu_normalizer | 2.4.0 | Unicode-3.0 | crates.io |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | crates.io |
| icu_properties | 2.4.0 | Unicode-3.0 | crates.io |
| icu_properties_data | 2.4.0 | Unicode-3.0 | crates.io |
| icu_provider | 2.4.0 | Unicode-3.0 | crates.io |
| ident_case | 1.0.1 | MIT/Apache-2.0 | crates.io |
| idna | 1.1.0 | MIT OR Apache-2.0 | crates.io |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | crates.io |
| if_chain | 1.0.3 | MIT/Apache-2.0 | crates.io |
| indexmap | 1.9.3 | Apache-2.0 OR MIT | crates.io |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | crates.io |
| inout | 0.1.4 | MIT OR Apache-2.0 | crates.io |
| ipnet | 2.12.2 | MIT OR Apache-2.0 | crates.io |
| is-macro | 0.3.8 | Apache-2.0 | crates.io |
| itertools | 0.13.0 | MIT OR Apache-2.0 | crates.io |
| itertools | 0.14.0 | MIT OR Apache-2.0 | crates.io |
| itertools | 0.15.0 | MIT OR Apache-2.0 | crates.io |
| itoa | 1.0.19 | MIT OR Apache-2.0 | crates.io |
| jiff | 0.2.46 | Unlicense OR MIT | crates.io |
| jiff | 1.0.2 | Unlicense OR MIT | crates.io |
| jiff-core | 0.1.8 | Unlicense OR MIT | crates.io |
| jiff-core | 1.0.1 | Unlicense OR MIT | crates.io |
| jiff-static | 0.2.46 | Unlicense OR MIT | crates.io |
| jiff-static | 1.0.2 | Unlicense OR MIT | crates.io |
| jiff-tzdb | 0.1.10 | Unlicense OR MIT | crates.io |
| jiff-tzdb | 1.0.0 | Unlicense OR MIT | crates.io |
| jiff-tzdb-platform | 0.1.3 | Unlicense OR MIT | crates.io |
| jiff-tzdb-platform | 1.0.0 | Unlicense OR MIT | crates.io |
| jni | 0.22.4 | MIT OR Apache-2.0 | crates.io |
| jni-macros | 0.22.4 | MIT OR Apache-2.0 | crates.io |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | crates.io |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | crates.io |
| jobserver | 0.1.35 | MIT OR Apache-2.0 | crates.io |
| json_dotpath | 1.1.0 | MIT | crates.io |
| jsonschema | 0.49.9 | MIT | crates.io |
| jsonschema-regex | 0.49.9 | MIT | crates.io |
| jsonschema-value | 0.49.9 | MIT | crates.io |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | crates.io |
| keccak | 0.1.6 | Apache-2.0 OR MIT | crates.io |
| lalrpop | 0.22.2 | Apache-2.0 OR MIT | crates.io |
| lalrpop-util | 0.22.2 | Apache-2.0 OR MIT | crates.io |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | crates.io |
| libc | 0.2.191 | MIT OR Apache-2.0 | crates.io |
| libloading | 0.8.9 | ISC | crates.io |
| libm | 0.2.16 | MIT | crates.io |
| linked-hash-map | 0.5.6 | MIT/Apache-2.0 | crates.io |
| linked_hash_set | 0.1.6 | Apache-2.0 | crates.io |
| litemap | 0.8.3 | Unicode-3.0 | crates.io |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | crates.io |
| log | 0.4.35 | MIT OR Apache-2.0 | crates.io |
| logos | 0.16.1 | MIT OR Apache-2.0 | crates.io |
| logos-codegen | 0.16.1 | MIT OR Apache-2.0 | crates.io |
| logos-derive | 0.16.1 | MIT OR Apache-2.0 | crates.io |
| loom | 0.7.3 | MIT | crates.io |
| lru-slab | 0.1.3 | MIT OR Apache-2.0 OR Zlib | crates.io |
| matchers | 0.2.0 | MIT | crates.io |
| memchr | 2.8.3 | Unlicense OR MIT | crates.io |
| micromap | 0.3.0 | MIT | crates.io |
| miette | 7.6.0 | Apache-2.0 | crates.io |
| miette-derive | 7.6.0 | Apache-2.0 | crates.io |
| minimal-lexical | 0.2.1 | MIT/Apache-2.0 | crates.io |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | crates.io |
| mio | 1.2.5 | MIT | crates.io |
| new_debug_unreachable | 1.0.6 | MIT | crates.io |
| nix | 0.32.0 | MIT | crates.io |
| nohash-hasher | 0.2.0 | Apache-2.0 OR MIT | crates.io |
| nom | 7.1.3 | MIT | crates.io |
| nonempty | 0.12.0 | MIT | crates.io |
| nu-ansi-term | 0.50.3 | MIT | crates.io |
| num | 0.4.3 | MIT OR Apache-2.0 | crates.io |
| num-bigint | 0.4.8 | MIT OR Apache-2.0 | crates.io |
| num-bigint-dig | 0.8.6 | MIT/Apache-2.0 | crates.io |
| num-cmp | 0.1.0 | MIT/Apache-2.0 | crates.io |
| num-complex | 0.4.6 | MIT OR Apache-2.0 | crates.io |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | crates.io |
| num_cpus | 1.17.0 | MIT OR Apache-2.0 | crates.io |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | crates.io |
| num-iter | 0.1.46 | MIT OR Apache-2.0 | crates.io |
| num-rational | 0.4.2 | MIT OR Apache-2.0 | crates.io |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | crates.io |
| object | 0.39.1 | Apache-2.0 OR MIT | crates.io |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | crates.io |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 | crates.io |
| ordered-multimap | 0.7.3 | MIT | crates.io |
| outref | 0.5.2 | MIT | crates.io |
| par-core | 2.0.0 | Apache-2.0 | crates.io |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | crates.io |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | crates.io |
| pbkdf2 | 0.12.2 | MIT OR Apache-2.0 | crates.io |
| pem | 4.0.0 | MIT | crates.io |
| pem-rfc7468 | 0.7.0 | Apache-2.0 OR MIT | crates.io |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | crates.io |
| petgraph | 0.7.1 | MIT OR Apache-2.0 | crates.io |
| petgraph | 0.8.3 | MIT OR Apache-2.0 | crates.io |
| phf | 0.11.3 | MIT | crates.io |
| phf | 0.12.1 | MIT | crates.io |
| phf_generator | 0.11.3 | MIT | crates.io |
| phf_macros | 0.11.3 | MIT | crates.io |
| phf_shared | 0.11.3 | MIT | crates.io |
| phf_shared | 0.12.1 | MIT | crates.io |
| pico-args | 0.5.0 | MIT | crates.io |
| pin-project-lite | 0.2.18 | Apache-2.0 OR MIT | crates.io |
| pkcs1 | 0.7.5 | Apache-2.0 OR MIT | crates.io |
| pkcs5 | 0.7.1 | Apache-2.0 OR MIT | crates.io |
| pkcs8 | 0.10.2 | Apache-2.0 OR MIT | crates.io |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | crates.io |
| portable-atomic | 1.15.0 | Apache-2.0 OR MIT | crates.io |
| portable-atomic-util | 0.2.8 | Apache-2.0 OR MIT | crates.io |
| potential_utf | 0.1.6 | Unicode-3.0 | crates.io |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 | crates.io |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | crates.io |
| precomputed-hash | 0.1.1 | MIT | crates.io |
| pretty | 0.12.5 | MIT | crates.io |
| prettyplease | 0.2.37 | MIT OR Apache-2.0 | crates.io |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | crates.io |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | crates.io |
| psm | 0.1.32 | MIT OR Apache-2.0 | crates.io |
| quick-xml | 0.42.0 | MIT | crates.io |
| quinn | 0.11.12 | MIT OR Apache-2.0 | crates.io |
| quinn-proto | 0.11.19 | MIT OR Apache-2.0 | crates.io |
| quinn-udp | 0.5.16 | MIT OR Apache-2.0 | crates.io |
| quote | 1.0.47 | MIT OR Apache-2.0 | crates.io |
| radium | 0.7.0 | MIT | crates.io |
| rand | 0.10.4 | MIT OR Apache-2.0 | crates.io |
| rand | 0.8.8 | MIT OR Apache-2.0 | crates.io |
| rand | 0.9.5 | MIT OR Apache-2.0 | crates.io |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 | crates.io |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 | crates.io |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | crates.io |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | crates.io |
| rand_core | 0.9.5 | MIT OR Apache-2.0 | crates.io |
| rand_pcg | 0.10.3 | MIT OR Apache-2.0 | crates.io |
| rayon | 1.12.0 | MIT OR Apache-2.0 | crates.io |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | crates.io |
| recursive | 0.1.1 | MIT | crates.io |
| recursive-proc-macro-impl | 0.1.1 | MIT | crates.io |
| redox_syscall | 0.5.18 | MIT | crates.io |
| ref-cast | 1.0.27 | MIT OR Apache-2.0 | crates.io |
| ref-cast-impl | 1.0.27 | MIT OR Apache-2.0 | crates.io |
| referencing | 0.49.9 | MIT | crates.io |
| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | crates.io |
| r-efi | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | crates.io |
| regex | 1.13.2 | MIT OR Apache-2.0 | crates.io |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | crates.io |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | crates.io |
| relative-path | 2.0.3 | MIT OR Apache-2.0 | crates.io |
| reqsign | 0.20.8 | Apache-2.0 | crates.io |
| reqsign-aws-core | 3.3.0 | Apache-2.0 | crates.io |
| reqsign-aws-v4 | 3.4.0 | Apache-2.0 | crates.io |
| reqsign-azure-storage | 3.3.1 | Apache-2.0 | crates.io |
| reqsign-command-execute-tokio | 3.0.8 | Apache-2.0 | crates.io |
| reqsign-core | 3.3.3 | Apache-2.0 | crates.io |
| reqsign-file-read-tokio | 3.0.8 | Apache-2.0 | crates.io |
| reqsign-google | 3.3.0 | Apache-2.0 | crates.io |
| reqsign-http-send-reqwest | 4.0.8 | Apache-2.0 | crates.io |
| reqwest | 0.12.28 | MIT OR Apache-2.0 | crates.io |
| reqwest | 0.13.5 | MIT OR Apache-2.0 | crates.io |
| ring | 0.17.14 | Apache-2.0 AND ISC | crates.io |
| rquickjs | 0.10.0 | MIT | crates.io |
| rquickjs-core | 0.10.0 | MIT | crates.io |
| rquickjs-macro | 0.10.0 | MIT | crates.io |
| rquickjs-sys | 0.10.0 | MIT | crates.io |
| rsa | 0.9.10 | MIT OR Apache-2.0 | crates.io |
| rustc-hash | 2.1.3 | Apache-2.0 OR MIT | crates.io |
| rustc-literal-escaper | 0.0.8 | Apache-2.0 OR MIT | crates.io |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | crates.io |
| rust_decimal | 1.43.0 | MIT | crates.io |
| rust_decimal_macros | 1.40.0 | MIT | crates.io |
| rust-ini | 0.21.3 | MIT | crates.io |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT | crates.io |
| rustls-native-certs | 0.8.5 | Apache-2.0 OR ISC OR MIT | crates.io |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | crates.io |
| rustls-platform-verifier | 0.7.1 | MIT OR Apache-2.0 | crates.io |
| rustls-platform-verifier-android | 0.2.0 | MIT OR Apache-2.0 | crates.io |
| rustls-webpki | 0.103.17 | ISC | crates.io |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | crates.io |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | crates.io |
| salsa20 | 0.10.2 | MIT OR Apache-2.0 | crates.io |
| same-file | 1.0.6 | Unlicense/MIT | crates.io |
| schannel | 0.1.30 | MIT | crates.io |
| schemars | 0.9.0 | MIT | crates.io |
| schemars | 1.2.3 | MIT | crates.io |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | crates.io |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | crates.io |
| scrypt | 0.11.0 | MIT OR Apache-2.0 | crates.io |
| security-framework | 3.7.0 | MIT OR Apache-2.0 | crates.io |
| security-framework-sys | 2.17.0 | MIT OR Apache-2.0 | crates.io |
| self_cell | 1.3.0 | Apache-2.0 OR GPL-2.0-only | crates.io |
| semver | 1.0.28 | MIT OR Apache-2.0 | crates.io |
| send_wrapper | 0.6.0 | MIT/Apache-2.0 | crates.io |
| seq-macro | 0.3.6 | MIT OR Apache-2.0 | crates.io |
| serde | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_derive_internals | 0.29.1 | MIT OR Apache-2.0 | crates.io |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | crates.io |
| serde_path_to_error | 0.1.20 | MIT OR Apache-2.0 | crates.io |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | crates.io |
| serde_with | 3.25.0 | MIT OR Apache-2.0 | crates.io |
| serde_with_macros | 3.25.0 | MIT OR Apache-2.0 | crates.io |
| sha1 | 0.10.7 | MIT OR Apache-2.0 | crates.io |
| sha1 | 0.11.0 | MIT OR Apache-2.0 | crates.io |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | crates.io |
| sha2 | 0.11.1 | MIT OR Apache-2.0 | crates.io |
| sha3 | 0.10.9 | MIT OR Apache-2.0 | crates.io |
| sharded-slab | 0.1.7 | MIT | crates.io |
| shlex | 1.3.0 | MIT OR Apache-2.0 | crates.io |
| shlex | 2.0.1 | MIT OR Apache-2.0 | crates.io |
| signal-hook-registry | 1.4.8 | MIT OR Apache-2.0 | crates.io |
| signature | 2.2.0 | Apache-2.0 OR MIT | crates.io |
| simd-adler32 | 0.3.10 | MIT | crates.io |
| simd_cesu8 | 1.2.0 | Apache-2.0 OR MIT | crates.io |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | crates.io |
| siphasher | 0.3.11 | MIT/Apache-2.0 | crates.io |
| siphasher | 1.0.4 | MIT OR Apache-2.0 | crates.io |
| slab | 0.4.12 | MIT | crates.io |
| smallvec | 1.16.6 | MIT OR Apache-2.0 | crates.io |
| smartstring | 1.0.1 | MPL-2.0+ | crates.io |
| smol_str | 0.3.7 | UNKNOWN | crates.io |
| socket2 | 0.6.5 | UNKNOWN | crates.io |
| spin | 0.9.9 | UNKNOWN | crates.io |
| spki | 0.7.3 | UNKNOWN | crates.io |
| stable_deref_trait | 1.2.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| stacker | 0.1.25 | UNVERIFIED (lookup rate-limited) | crates.io |
| static_assertions | 1.1.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| string_cache | 0.8.9 | UNVERIFIED (lookup rate-limited) | crates.io |
| string_enum | 1.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| strsim | 0.11.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| strum | 0.27.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| strum | 0.28.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| strum_macros | 0.27.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| strum_macros | 0.28.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| subtle | 2.6.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_allocator | 4.0.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_atoms | 9.0.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_common | 23.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_config | 5.0.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_config_macro | 1.0.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_ast | 25.0.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_codegen | 28.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_codegen_macros | 2.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_hooks | 0.9.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_parser | 41.1.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_transforms_base | 44.0.4 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_transforms_react | 50.0.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_transforms_typescript | 50.0.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_utils | 31.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ecma_visit | 25.0.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_eq_ignore_macros | 1.0.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_macros_common | 1.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_sourcemap | 10.0.4 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_ts_fast_strip | 53.0.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| swc_visit | 2.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| syn | 2.0.119 | UNVERIFIED (lookup rate-limited) | crates.io |
| syn | 3.0.10 | UNVERIFIED (lookup rate-limited) | crates.io |
| sync_wrapper | 1.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| synstructure | 0.14.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| tap | 1.0.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| term | 1.2.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| thiserror | 1.0.69 | UNVERIFIED (lookup rate-limited) | crates.io |
| thiserror | 2.0.21 | UNVERIFIED (lookup rate-limited) | crates.io |
| thiserror-impl | 1.0.69 | UNVERIFIED (lookup rate-limited) | crates.io |
| thiserror-impl | 2.0.21 | UNVERIFIED (lookup rate-limited) | crates.io |
| thread_local | 1.1.10 | UNVERIFIED (lookup rate-limited) | crates.io |
| time | 0.3.55 | UNVERIFIED (lookup rate-limited) | crates.io |
| time-core | 0.1.9 | UNVERIFIED (lookup rate-limited) | crates.io |
| time-macros | 0.2.32 | UNVERIFIED (lookup rate-limited) | crates.io |
| tiny-keccak | 2.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| tinystr | 0.8.5 | UNVERIFIED (lookup rate-limited) | crates.io |
| tinyvec | 1.13.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| tokio | 1.54.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| tokio-macros | 2.7.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| tokio-rustls | 0.26.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| tokio-util | 0.7.20 | UNVERIFIED (lookup rate-limited) | crates.io |
| toml_datetime | 1.1.3+spec-1.1.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| toml_edit | 0.25.20+spec-1.1.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| toml_parser | 1.1.6+spec-1.1.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| tower | 0.5.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| tower-http | 0.6.11 | UNVERIFIED (lookup rate-limited) | crates.io |
| tower-layer | 0.3.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| tower-service | 0.3.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| tracing | 0.1.44 | UNVERIFIED (lookup rate-limited) | crates.io |
| tracing-attributes | 0.1.31 | UNVERIFIED (lookup rate-limited) | crates.io |
| tracing-core | 0.1.36 | UNVERIFIED (lookup rate-limited) | crates.io |
| tracing-log | 0.2.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| tracing-subscriber | 0.3.23 | UNVERIFIED (lookup rate-limited) | crates.io |
| triomphe | 0.1.17 | UNVERIFIED (lookup rate-limited) | crates.io |
| try-lock | 0.2.5 | UNVERIFIED (lookup rate-limited) | crates.io |
| typed-arena | 2.0.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| typed-path | 0.13.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| typenum | 1.20.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-general-category | 1.1.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-ident | 1.0.27 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-id-start | 1.5.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-normalization | 0.1.26 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-script | 0.5.9 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-security | 0.1.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-segmentation | 1.13.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-width | 0.1.14 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-width | 0.2.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| unicode-xid | 0.2.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| untrusted | 0.7.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| untrusted | 0.9.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| url | 2.5.9 | UNVERIFIED (lookup rate-limited) | crates.io |
| utf8_iter | 1.1.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| utf_types | 1.0.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| uuid | 1.29.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| uuid-simd | 0.8.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| valuable | 0.1.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| version_check | 0.9.5 | UNVERIFIED (lookup rate-limited) | crates.io |
| vsimd | 0.8.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| walkdir | 2.5.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| want | 0.3.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| wasi | 0.11.1+wasi-snapshot-preview1 | UNVERIFIED (lookup rate-limited) | crates.io |
| wasip2 | 1.0.4+wasi-0.2.12 | UNVERIFIED (lookup rate-limited) | crates.io |
| wasm-bindgen | 0.2.130 | UNVERIFIED (lookup rate-limited) | crates.io |
| wasm-bindgen-futures | 0.4.80 | UNVERIFIED (lookup rate-limited) | crates.io |
| wasm-bindgen-macro | 0.2.130 | UNVERIFIED (lookup rate-limited) | crates.io |
| wasm-bindgen-macro-support | 0.2.130 | UNVERIFIED (lookup rate-limited) | crates.io |
| wasm-bindgen-shared | 0.2.130 | UNVERIFIED (lookup rate-limited) | crates.io |
| webpki-root-certs | 1.0.12 | UNVERIFIED (lookup rate-limited) | crates.io |
| webpki-roots | 1.0.12 | UNVERIFIED (lookup rate-limited) | crates.io |
| web-sys | 0.3.107 | UNVERIFIED (lookup rate-limited) | crates.io |
| web-time | 1.1.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| winapi-util | 0.1.11 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows_aarch64_gnullvm | 0.52.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows_aarch64_msvc | 0.52.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-core | 0.100.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-core | 0.62.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows_i686_gnu | 0.52.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows_i686_gnullvm | 0.52.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows_i686_msvc | 0.52.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-implement | 0.100.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-implement | 0.60.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-interface | 0.100.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-interface | 0.59.3 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-link | 0.100.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-link | 0.2.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-result | 0.100.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-result | 0.4.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-strings | 0.100.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-strings | 0.5.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-sys | 0.52.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-sys | 0.61.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows-targets | 0.52.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows_x86_64_gnu | 0.52.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows_x86_64_gnullvm | 0.52.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| windows_x86_64_msvc | 0.52.6 | UNVERIFIED (lookup rate-limited) | crates.io |
| winnow | 1.0.5 | UNVERIFIED (lookup rate-limited) | crates.io |
| wit-bindgen | 0.57.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| writeable | 0.6.4 | UNVERIFIED (lookup rate-limited) | crates.io |
| wyz | 0.5.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| yoke | 0.8.4 | UNVERIFIED (lookup rate-limited) | crates.io |
| yoke-derive | 0.8.4 | UNVERIFIED (lookup rate-limited) | crates.io |
| zen-engine | 2.1.8 | UNVERIFIED (lookup rate-limited) | crates.io |
| zen-expression | 2.1.8 | UNVERIFIED (lookup rate-limited) | crates.io |
| zen-macros | 2.1.8 | UNVERIFIED (lookup rate-limited) | crates.io |
| zen-tmpl | 2.1.8 | UNVERIFIED (lookup rate-limited) | crates.io |
| zen-types | 2.1.8 | UNVERIFIED (lookup rate-limited) | crates.io |
| zerocopy | 0.8.64 | UNVERIFIED (lookup rate-limited) | crates.io |
| zerocopy-derive | 0.8.64 | UNVERIFIED (lookup rate-limited) | crates.io |
| zerofrom | 0.1.8 | UNVERIFIED (lookup rate-limited) | crates.io |
| zerofrom-derive | 0.1.8 | UNVERIFIED (lookup rate-limited) | crates.io |
| zeroize | 1.9.2 | UNVERIFIED (lookup rate-limited) | crates.io |
| zeroize_derive | 1.5.0 | UNVERIFIED (lookup rate-limited) | crates.io |
| zerotrie | 0.2.5 | UNVERIFIED (lookup rate-limited) | crates.io |
| zerovec | 0.11.9 | UNVERIFIED (lookup rate-limited) | crates.io |
| zerovec-derive | 0.11.7 | UNVERIFIED (lookup rate-limited) | crates.io |
| zip | 9.8.1 | UNVERIFIED (lookup rate-limited) | crates.io |
| zlib-rs | 0.6.8 | UNVERIFIED (lookup rate-limited) | crates.io |
| zmij | 1.0.23 | UNVERIFIED (lookup rate-limited) | crates.io |
