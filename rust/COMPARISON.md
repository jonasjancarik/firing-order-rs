# Firing Order reference comparison

All **27 of 27** exterior renders matched the original C++ PCM16 sample for
sample on Windows x64. Each pair contains 240,000 stereo frames at 48 kHz.
Across 12,960,000 channel samples the maximum absolute difference was zero.

Both engines ran from seed zero with the same five seconds of controls in
10 ms blocks. Each trace uses that engine's idle and redline, including
partial and full throttle at fixed speed, a run to 101% of redline, a
120 ms cut, reacceleration and lift-off. See [trace](examples/verify.rs)
and [reproduction steps](README.md#verify-against-c).

WAV pairs are generated locally in `rust/target/comparison/`. Rerun the comparison after cleaning
the target directory. The SHA-256 column covers each complete reference
WAV, including its header. The paired files had the same hash.

| # | Preset | Local WAVs | SHA-256 |
| --- | --- | --- | --- |
| 1 | Muscle V8 | `rust-1.wav` · `upstream-1.wav` | `d5de3bccbf85fde06389ca0a4dc5adc73e89a41dc19f587de11ab62da7c9e142` |
| 2 | Supercharged V8 | `rust-2.wav` · `upstream-2.wav` | `6ca48da5b812fc944882d5d90fea6d217aca17a1fac2aa14459b4be81b0637a9` |
| 3 | Flat-plane V8 | `rust-3.wav` · `upstream-3.wav` | `04aa7c599e3fc5e0529626d2e73aaf2eb16c16abe09eeaa959f1c8bc0f79a2a1` |
| 4 | Exotic V10 | `rust-4.wav` · `upstream-4.wav` | `6d04e851c5e6c47f20d8a6a36f302213b879c273f06d2b15e9e1109706c77d44` |
| 5 | Grand Tourer V12 | `rust-5.wav` · `upstream-5.wav` | `eb7eae7ae717bd2cbe1fe223e00902d8667cbee2327a3a4bfb513c6a8492f5e4` |
| 6 | Grand Prix V10 | `rust-6.wav` · `upstream-6.wav` | `a57dc503639dc877f15099b7f7e4975f8bb139f7c26d4635abb22b2683e5a611` |
| 7 | Air-cooled Flat-six | `rust-7.wav` · `upstream-7.wav` | `56a403299c2dbe11b398c291e37d2961c78f30d827f9030981158fb9c3e89563` |
| 8 | Turbo Straight-six | `rust-8.wav` · `upstream-8.wav` | `fcde8e32550b34f74306d79c78de222ac7e4fd4fe52c49584ec7b4f600d3de12` |
| 9 | Rally Five-cylinder | `rust-9.wav` · `upstream-9.wav` | `a2a8dccc51ff4f9b189de1f676f81cf033226d456fe4f1eed63b9660f91f2f86` |
| 10 | Hot Hatch Four | `rust-10.wav` · `upstream-10.wav` | `c6251c4b19ce9860ac0f790b59a5d741b967764862c9948901bad532ed3f11fc` |
| 11 | Boxer Four Turbo | `rust-11.wav` · `upstream-11.wav` | `d3bcf27f0055639f7eb8a0655a99546486e01a3b04984bbc156ae4c67885e702` |
| 12 | Twin-rotor Rotary | `rust-12.wav` · `upstream-12.wav` | `abce7daaca9071d78ce237cd51f6f37bc862d15a129294dee5f2bbf46fcb2080` |
| 13 | Cruiser V-twin | `rust-13.wav` · `upstream-13.wav` | `fb56dd5b9f3eb920954a9fb7138d6052e8dd9e095e81e499c3cfd5306a4c6d1f` |
| 14 | Superbike Four | `rust-14.wav` · `upstream-14.wav` | `56a499c277876a032676f67cb9d2927c0630334e833b6e49de8d997f28df8197` |
| 15 | Two-stroke Dirt Bike | `rust-15.wav` · `upstream-15.wav` | `822246cfebfb438b55d1165a9aa4601fb7416fd09a4af014c98632d820e2bb0b` |
| 16 | Semi-truck Diesel | `rust-16.wav` · `upstream-16.wav` | `26f94e0f4db2c66d38e5f2594a94036d45b47489d67c6b686c348be148920607` |
| 17 | Radial Aircraft | `rust-17.wav` · `upstream-17.wav` | `14098f58418afd997cd13b0008c7b51d496823cb6272450f48b8687426e908cd` |
| 18 | Fighter-plane V12 | `rust-18.wav` · `upstream-18.wav` | `a2eac3bfd7752289dfe35e6c872e8c89e395f6456a92c99b8a5d9f00d6924b56` |
| 19 | Fart Engine | `rust-19.wav` · `upstream-19.wav` | `b52a154a48c78bf053553bd3a63d2e3d63536e7c760c908452c074a76aeb2de1` |
| 20 | 1.9 TDI | `rust-20.wav` · `upstream-20.wav` | `994e75276e38a0ed14a5436e71d972e8ced962d6016766d99fae7d1dac6eae40` |
| 21 | Street Triple | `rust-21.wav` · `upstream-21.wav` | `6df125cff5232690220961a9b93432bf1b33b3295d2c15d7684f933d36ede580` |
| 22 | 2.0 TSI EA888 | `rust-22.wav` · `upstream-22.wav` | `e233a468e90af84e9f398818303093145b0f5df5784b3f3c705667d101ad2ff3` |
| 23 | VW Type 1 Flat-four | `rust-23.wav` · `upstream-23.wav` | `f8e8b7ee11243f322ebb4d5a639fbe578f5de664620cb40c0c75394f87e4c0df` |
| 24 | 4-Rotor Wankel | `rust-24.wav` · `upstream-24.wav` | `3dae1255243801bce94c1ccf0b628cff4e6487eb3b3f929b3bbda7101590b2fa` |
| 25 | Cosworth GMA V12 | `rust-25.wav` · `upstream-25.wav` | `72e5c3cd2fcc54990f3c7fa4a441bfd9c7a281122e0ae460ba96ba40eb0edc32` |
| 26 | VQ35 Trumpet V6 | `rust-26.wav` · `upstream-26.wav` | `febcf2a33f955c227da966719cf6c80f89c34b641b195e7baba4a61631df8356` |
| 27 | 2 AM Fart Can Civic | `rust-27.wav` · `upstream-27.wav` | `0c75bc202224b00a9dfc61315e651efb9a56a3f4037998bb9f4ff81edc62f528` |

These results cover the controls above on this toolchain. Different math
libraries may introduce rounding differences. The 44.1 kHz converter is
Rust-specific and has separate tests for filter response, timing, reset and
block boundaries.
