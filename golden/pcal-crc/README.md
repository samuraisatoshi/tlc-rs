# golden/pcal-crc

`pcal.Validator` writes these warning windows on the pinned jar.

Run `1` spec per temporary directory containing sibling `.tla` modules:

```sh
java -cp <jar> tla2sany.SANY <spec>.tla
```

Each window captures contiguous validator lines after `Parsing file .../<spec>.tla` (`Labels added.`, `Warning: symbols were renamed.`, and `!! WARNING:`).
`cargo xtask pcal-crc` compares each window byte-for-byte without whitespace normalization.

Each spec folder stores `janela.txt` (validator window) and `oraculo.txt` (jar exit status and failure cause).
When the jar fails with an empty `janela.txt`, `pcal-crc` classifies the run as incomplete rather than parity.

jar: .refs/tla2tools.jar

sha256: 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88

specs: 14 (8 with warning, 2 without warning, 4 without jar window)
