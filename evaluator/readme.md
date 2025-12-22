# `evaluator`

`evaluator` je CLI (Command Line Interface) nástroj pro vyhodnocení extrahovaných entit a vytvoření vektoru ztrátových hodnot (vektor příznaků).

Pro více informací viz diplomová práce "Sémantická korespondence obrazu a řeči"

## Funkce:
Z poskytnuté ztrátové tabulky, referenčního popisu a extrahovaných entit je vytvořen vektor čísel, které představují ztrátové hodnoty pro jednotlivé kategorie chyb. 
Výstupem je csv se dvěma sloupci - prvním je název příznaku a druhým je samotná hodnota

## Použití:
```
$ evaluator [OPTIONS] <SCENE_FILE> <LOSS_FILE> <EXTRACTS_FILE> <OUT_FILE>

Arguments:
  <SCENE_FILE>     path to the file with reference description of the image (.json)
  <LOSS_FILE>      path to the file with corresponding SPGF grammar (.spgf)
  <EXTRACTS_FILE>  path to the file with text that should be parsed
  <OUT_FILE>       path to file where output will be stored (in csv format)

Options:
  -l, --log-level <LOG_LEVEL>  level of logging details (into stderr) 
                               [default: trace] 
                               [possible values: warn, info, debug, trace, error, off]

      --logstdout              print the logging information into stdout instead of stderr

  -d, --dump                   print the output also into stdout

  -c, --csv                    print the output (into stdout, when --dump is set) in a csv format

  -v, --verbose                print more details

  -h, --help                   Print help
```
Pozn.: *Tuto integrovanou nápovědu lze také vyvolat příkazem `evaluator --help`*

### Příklady použití:
Výpočet vektoru příznaků z daných extraktů s ohledem na daný referenční popis a ztrátovou tabulku
```
$ evaluator path/to/ref/desc.json path/to/loss_table.json path/to/extracts.json path/to/output.csv
```
Výpočet vektoru příznaků z daných extraktů s ohledem na daný referenční popis a ztrátovou tabulku s výpisem výsledku do stdout
```
$ evaluator path/to/ref/desc.json path/to/loss_table.json path/to/extracts.json path/to/output.csv --dump
```
Výpočet vektoru příznaků z daných extraktů s ohledem na daný referenční popis a ztrátovou tabulku s výpisem výsledku do stdout ve formátu csv
```
$ evaluator path/to/ref/desc.json path/to/loss_table.json path/to/extracts.json path/to/output.csv --dump --csv
```

## Kompilace a spuštění
Zkompilované spustitelné binární soubory jsou v adresáři `compiled`:
- pro Windows `compiled/evaluator.exe`
- pro Linux `compiled/evaluator`

Kompilace provádějte pomocí skriptu `builder_script.sh`, který zařídí kompilace pro obě platformy a umístění výstupů na očekávané místo.
Pro kompilaci je vyžadován `rust` a `cargo` (instalace pomocí toolchainu [rustup](https://rustup.rs))
