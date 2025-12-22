# `extractor`

`extractor` je CLI (Command Line Interface) nástroj pro extrakci sémantických entit z textu pomocí SPGF gramatik s ohledem na daný referenční popis.

Pro více informací viz diplomová práce "Sémantická korespondence obrazu a řeči".

## Funkce:
- vstupem je množina objektů `ParseResult` (výstup příkazu `spgf_cli parse`) spolu s referenčním popisem scény
- ze vstupních dat jsou extrahované sémantické entity podle předem daných struktur (viz DP "Sémantická korespondence obrazu a řeči") 
- tyto extrahované entity jsou uložené do zvoleného souboru v JSON formátu

## Použití:
```
$ extractor [OPTIONS] <SCENE_FILE> <INPUT> <OUT_FILE>

Arguments:
  <SCENE_FILE>  path to the file with reference description of the image (.json)
  <INPUT>       path to file where parsing results are stored (.json)
  <OUT_FILE>    path to file where output will be stored

Options:
  -f, --save-filtered <SAVE_FILTERED>  path to file where filtered parsing results will be stored

  -l, --log-level <LOG_LEVEL>          level of logging details (into stderr) 
                                       [default: trace] 
                                       [possible values: warn, info, debug, trace, error, off]

      --logstdout                      print the logging information into stdout instead of stderr

  -h, --help                           Print help
```
Pozn.: *Tuto integrovanou nápovědu lze také vyvolat příkazem `extractor --help`*

## Příklady použití:
Extrakce sémantických entit ze souboru `parse_results.json` a uložení extraktů do `output.json`:
```
$ extractor path/to/ref/desc.json path/to/parse_results.json  path/to/output.json
```

## Kompilace a spuštění
Zkompilované spustitelné binární soubory jsou v adresáři `compiled`:
- pro Windows `compiled/extractor.exe`
- pro Linux `compiled/extractor`

Kompilace provádějte pomocí skriptu `builder_script.sh`, který zařídí kompilace pro obě platformy a umístění výstupů na očekávané místo.
Pro kompilaci je vyžadován `rust` a `cargo` (instalace pomocí toolchainu [rustup](https://rustup.rs))
