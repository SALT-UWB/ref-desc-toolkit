# `inspector`

## Co to je?
`inspector` je CLI nástroj pro analýzu referenčních popisů. 
Cílem je tvorba vizualizací a přehledů pro lepší přehlednost (ve srovnání s procházením "surových" JSON souborů).

## Funkce:
1. zobrazení objektů v obrázku
    - vykreslení bounding-boxů se jmenovkou objektu (volitelně)
    - možnost filtrace objektů (viz sekce Filtrace)
    - možnost GUI pop-up okna s obrázkem a vykreslenými objekty
    - možnost uložení upraveného obrázku (s bboxy) do souboru
2. výpis základních informací o referenčním popisu:
    - cesta k referenčnímu popisu i obrázku
    - velikost obrázku
    - počet definovaných objektů
    - počet unikátních atributů (podle názvu)
    - počet unikátních tagů
    - počet vazeb mezi objekty
3. výpis objektů s možností filtrace (viz [Filtrace](#filtrace))
4. výpis všech atributů
5. výpis všech tagů
6. výpis všech vazeb (tripletů)


## Použití:
```
$ inspector [OPTIONS] <REF_DESC_FILE>

Arguments:
  <REF_DESC_FILE>
          path to the file with reference description (.json)

Options:
  -l, --log-level <LOG_LEVEL>
          level of logging details (into stderr)

          [default: trace]
          [possible values: warn, info, debug, trace, error, off]

      --logstdout
          print the logging information into stdout instead of stderr

  -i, --image <IMAGE_PATH>
          path to the file with the original image (affects only `show_objects`)

      --stats
          print basic statistics of the provided reference description

      --list_objects
          list all the objects that are in the reference description

      --list_tags
          list all the tags that are in the reference description

  -c, --list_connections
          list all the tags that are in the reference description

  -a, --list_attributes
          list all the attributes that are in the reference description

      --nogroup
          if set, objects containing "group" tag will be excluded (affects only `show_objects`)

      --nolabel
          if set, bounding boxes will not have labels

      --label_size <LABEL_FONT_SIZE>
          font size for the labels

          [default: 20]

  -t, --tag <TAG_QUERY>
          include objects that have at least one of the given tags (affects only `show_objects`)

          values starting with `!` will be considered negated 
          (meaning you don't want objects with those tags)

  -n, --name <NAME_QUERY>
          include objects that match the given names (affects only `show_objects`)

          matching is done by 'starts-with' so you can specify just first few letters values 
          starting with `!` will be considered negated (meaning you don't want objects with 
          names starting by that string)

      --query-combine-method <QUERY_COMBINE_METHOD>
          boolean operator for the final filter decision (combining tags and names)

          [default: and]
          [possible values: and, or]

  -s, --show_objects
          draw bounding boxes around the objects and show the output

      --nogui
          don't show the GUI pop-up window with image with drawn bboxes

  -o, --out <OUT_IMG>
          path where to save the image with bboxes

  -f, --force
          create necessary directories and overwrite anything that stands 
          in the way when saving the output image

  -h, --help
          Print help (see a summary with '-h')
```
Pozn.: *Tuto integrovanou nápovědu lze také vyvolat příkazem `inspector --help`*

## Filtrace
Pro zobrazení a vypsání objektů je možné použít filtraci, která omezí, které objekty budou vypsané či vykreslené s bboxy.
- filtrovat lze objekty podle jejich názvů či tagů
- je možné zadat více filtrů naráz 
- filtry začínající `!` budou brány jako negované

Filtrace objektů funguje následovně:
1. pokud je aktivní flag `--nogroup`, budou vyřazené "skupinové" objekty (= objekty s tagem `group`)
2. pokud nejsou specifikované žádné filtry, budou zbývající objekty použity všechny
3. pokud jsou specifikované nějaké filtry, budou zbývající objekty jsou filtrované následovně:

    - pokud jsou specifikované filtry pro názvy, bude vypočtena logická hodnota `name_ok`, která bude `true` pro každý objekt, jehož název začíná alespoň jedním z pozitivních filtrů a žádným z negativních filtrů.

        **Příklad**: pro list filtrů [`foo`, `bar`, `!bars`] bude `name_ok` nabývat `true` pro všechny objekty, 
    jejichž názvy začínají na `foo` nebo `bar`, ale nesmí začínat na `bars`.

    - pokud jsou specifikované filtry pro tagy, bude vypočtena logická hodnota `tag_ok`, která bude true pro každý objekt, jehož tagy obsahují alespoň jeden z pozitivních filtrů a žádný z negativních filtrů.   

        **Příklad**: pro list filtrů [`foo`, `bar`, `!baz`] bude `tag_ok` nabývat `true` pro všechny objekty, které mají tagy `foo` nebo `bar`, ale nesmí mít tag `baz`. 

    - pokud nejsou specifikované žádné filtry na názvy (resp. tagy), pak jsou hodnoty `name_ok` (resp. `tag_ok`) automaticky `true`

    - z hodnot `name_ok` a `tag_ok` je vypočtena výsledná hodnota `ok` podle zvolené operace (logické `AND` nebo `OR`). 
    Pokud je výsledná hodnota `false`, bude objekt vyřazen.

## Příklady použití
vypsání integrované nápovědy:
```
$ inspector --help
```
vypsání zkrácené integrované nápovědy:
```
$ inspector -h
```
vypsání základních statistik o referenčním popisu:
```
$ inspector path/to/ref/desc/file.json --stats
```
vypsání všech objektů, tagů a vazeb v referenčním popisu:
```
$ inspector path/to/ref/desc/file.json --list-objects --list-tags --list-connections
```
vypsání všech ne-skupinových objektů s tagem "person" a jejich zobrazení (bounding boxy + popisky) na obrázku (v pop-up GUI okně):
```
$ inspector path/to/ref/desc/file.json --image path/to/image.png --list-objects --tag person --nogroup --show-objects
```
zobrazení bounding boxů všech ne-skupinových objektů, které mají tag "person" nebo "animal" a uložení tohoto obrázku (bez pop-up okna):
```
$ inspector path/to/ref/desc/file.json --image path/to/image.png --list-objects --tag person --tag animal --nogroup --show-objects --nogui --out path/to/output/image.png
```
stejně jako v předchozím příkladu, ale s použitím zkrácených flagů:
```
$ inspector path/to/ref/desc/file.json -i path/to/image.png --lo -t person -t animal --nogroup --so --nogui -o path/to/output/image.png
```
zobrazení bounding boxů všech objektů, jejichž název začíná na "sh" a mají tag "clothing":
```
$ inspector path/to/ref/desc/file.json -i path/to/image.png -n sh --so -t clothing
```
vypsání a zobrazení bounding boxů všech ne-skupinových objektů, které mají tag "person" a NEzačínají na "man":
```
$ inspector path/to/ref/desc/file.json -i path/to/image/png --so -t person -n "!man" --nogroup --lo
```

## Kompilace a spuštění
Zkompilované spustitelné binární soubory jsou v adresáři `compiled`:
- pro Windows `compiled/inspector.exe`
- pro Linux `compiled/inspector`

Kompilace provádějte pomocí skriptu `builder_script.sh`, který zařídí kompilace pro obě platformy a umístění výstupů na očekávané místo.
Pro kompilaci je vyžadován `rust` a `cargo` (instalace pomocí toolchainu [rustup](https://rustup.rs))
