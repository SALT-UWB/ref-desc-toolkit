# `visualizer`

`visualizer` je CLI nástroj pro generování interaktivních vizualizací výsledků parsování (viz repo `SPGFparser/spgf_cli`)

## Funkce:
- vstupem je `.json` soubor s výstupem parsování 
- výstupem je množina `.html`, `.css` a `.txt` souborů, které tvoří interaktivní vizualizaci určenou pro zobrazení v prohlížeči
- výstup je obarven s využitím Treesitteru, nicméně je možné barevný výstup vypnout a použít pouze plaintext
- podoba výstupu lze ovlivnit vstupním argument pro filtrování pravidel (viz sekce [Filtrování pravidel](#filtrování-pravidel))
- lze použít existují `.css` soubory pro změnu barev, nebo nechat vygenerovat výchozí (viz argument `--css` a `--trees-css`)
- lze přepnout do "rychlého" režimu, který negeneruje žádné soubory, pouze vypíše data do konzole (`stdout`) v lidsky čitelném formátu

## Podoba výstupu
Výstup má podobu tabulek, kde:
- sloupce odpovídají jednotlivým tokenům, 
- řádky odpovídají jednotlivým pravidlům
- obsah buněk odpovídá jednotlivým derivačním stromům, pro které došlo k podchycení tokenu pravidlem

![legenda](./legenda.svg "Legenda")

### Filtrování pravidel
Pro lepší přehlednost je možné při generování vizualizace filtrovat zobrazovaná pravidla podle 4 různých filtrů:
- zobrazit úplně všechna pravidla
- zobrazit pouze "veřejná" pravidla gramatiky (kořenová pravidla derivačních stromů)
- zobrazit pouze pravidla s nějakou maximální hloubkou (přes všechny derivační stromy)
- zobrazit pouze pravidla, jejichž název odpovídá danému regulárnímu výrazu (grep-like matching)

Pro konkrétní syntax, viz nápověda k argumentu `--filter`.

## Použití:
```
$ visualizer [OPTIONS] <INPUT_FILE> <OUTPUT_DIR>

Arguments:
  <INPUT_FILE>
          path to file where the parsed results are stored

  <OUTPUT_DIR>
          path to some (existing!) directory where the output files will be stored

Options:
  -c, --css <CSS>
          path to existing CSS file that will be linked by the output html file

          If left empty, default css file will be created and linked.

  -t, --trees-css <TREES_CSS>
          path to existing CSS file that will be linked by the parsing-tree html files

          If left empty, default css file will be created and linked.

  -r, --no-highlight
          skip the highlighting step (for the parse trees) and use just raw txt files

          this will be slightly faster, but the html links will be pointing only 
          to plain .txt files without any formatting or colors

  -f, --filter <FILTER>
          what filter to use for displaying table lines (rule filtering)

          - to display only public rules, use "PublicRules" or "pr"
          - to display all rules, use "All" or "a"
          - to display rules with some maximum depth, use "depth:<u32>" or "d:<u32>"
          - to display rules which name match given regex, use "regex:<regex>" or "r:<regex>"

          [default: Filter::PublicRules]

  -l, --log-level <LOG_LEVEL>
          level of logging details (into stderr)

          [default: trace]
          [possible values: warn, info, debug, trace, error, off]

      --logstdout
          print the logging information into stdout instead of stderr

  -q, --quick
          print just the results into console in human readable format, skip the html generation

  -h, --help
          Print help (see a summary with '-h')
```
Pozn.: *Tuto integrovanou nápovědu lze také vyvolat příkazem `visualizer --help`*

## Příklady použití:
Zpracování `parsing_results.json` ve výchozím nastavení:
```
$ visualizer path/to/parsing_results.json path/to/output_dit 
```
Aplikace filtru: pouze pravidla s maximální hloubkou 3:
```
$ visualizer path/to/parsing_results.json path/to/output_dit --filter depth:3
```
Aplikace filtru: pouze pravidla s maximální hloubkou 2 (zkrácená verze argumentů)
```
$ visualizer path/to/parsing_results.json path/to/output_dit -f d:2
```
Rychlý výpis, bez generování html souborů
```
$ visualizer path/to/parsing_results.json path/to/output_dit --quick
```
Vypnutí syntax-highlighteru pro derivační stromy, práce s plaintext výstupy
```
$ visualizer path/to/parsing_results.json path/to/output_dit --raw
```

## Kompilace a spuštění
Zkompilované spustitelné binární soubory jsou v adresáři `compiled`:
- pro Windows `compiled/visualizer.exe`
- pro Linux `compiled/visualizer`

Kompilace provádějte pomocí skriptu `builder_script.sh`, který zařídí kompilace pro obě platformy a umístění výstupů na očekávané místo.
Pro kompilaci je vyžadován `rust` a `cargo` (instalace pomocí toolchainu [rustup](https://rustup.rs))
