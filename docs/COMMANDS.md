# Command reference

Generated from the candidate executable. Laboratory guides describe additional domain arguments. [Workstation guide](WORKSTATION.md)

## archimedes

```text
An offline-first, terminal-native scientific workstation for engineering, mathematics, quantum computing, astronomy, electronics and the exploration of matter

Usage: archimedes [OPTIONS] [COMMAND]

Commands:
  atlas       Open the Scientific Discovery Atlas
  search      Search local scientific records and notebook titles
  datasets    Inspect and checksum embedded scientific datasets and visual assets
  matter      Molecular structures, periodic table, atomic orbitals, crystals and CMS events
  electrical  Electrical schematics, circuit analysis and educational computing
  astronomy   Offline astronomical observatory, geometric states and sky charts
  visualize   Interactive scientific 3D viewport
  cad         
  math        
  library     
  quantum     Open the circuit editor, quantum experiments or hardware adapter
  mechanics   Open an analytical mechanical experiment, or print its reproducible run record
  simulate    
  gallery     
  archive     
  legacy      
  doctor      
  config      
  help        Print this message or the help of the given subcommand(s)

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
  -V, --version        Print version
```

## archimedes atlas

```text
Open the Scientific Discovery Atlas

Usage: archimedes atlas [OPTIONS]

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes search

```text
Search local scientific records and notebook titles

Usage: archimedes search [OPTIONS] <QUERY>

Arguments:
  <QUERY>  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes datasets

```text
Inspect and checksum embedded scientific datasets and visual assets

Usage: archimedes datasets [OPTIONS] [ID]

Arguments:
  [ID]  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes matter

```text
Molecular structures, periodic table, atomic orbitals, crystals and CMS events

Usage: archimedes matter [OPTIONS] [ARGS]...

Arguments:
  [ARGS]...  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes electrical

```text
Electrical schematics, circuit analysis and educational computing

Usage: archimedes electrical [OPTIONS] [ARGS]...

Arguments:
  [ARGS]...  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes astronomy

```text
Offline astronomical observatory, geometric states and sky charts

Usage: archimedes astronomy [OPTIONS] [ARGS]...

Arguments:
  [ARGS]...  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes visualize

```text
Interactive scientific 3D viewport

Usage: archimedes visualize [OPTIONS] [ARGS]...

Arguments:
  [ARGS]...  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes cad

```text
Usage: archimedes cad [OPTIONS] [COMMAND]

Commands:
  open      
  example   
  convert   Export a drawing or supported exchange file; overwrite requires --force
  examples  
  help      Print this message or the help of the given subcommand(s)

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes cad open

```text
Usage: archimedes cad open [OPTIONS] <FILE>

Arguments:
  <FILE>  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes cad example

```text
Usage: archimedes cad example [OPTIONS] <NAME>

Arguments:
  <NAME>  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes cad convert

```text
Export a drawing or supported exchange file; overwrite requires --force

Usage: archimedes cad convert [OPTIONS] <INPUT> <OUTPUT>

Arguments:
  <INPUT>   
  <OUTPUT>  

Options:
      --force          
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes cad examples

```text
Usage: archimedes cad examples [OPTIONS]

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes math

```text
Usage: archimedes math [OPTIONS] [EXPERIMENT]

Arguments:
  [EXPERIMENT]  [possible values: pi]

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes library

```text
Usage: archimedes library [OPTIONS] [COMMAND]

Commands:
  search  
  help    Print this message or the help of the given subcommand(s)

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes library search

```text
Usage: archimedes library search [OPTIONS] <QUERY>

Arguments:
  <QUERY>  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes quantum

```text
Open the circuit editor, quantum experiments or hardware adapter

Usage: archimedes quantum [OPTIONS] [ARGS]...

Arguments:
  [ARGS]...  

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help

Topics: circuit, bloch, bell, deutsch, grover, qft, teleport, shor, slits, tunnel, random, crypto, history, hardware.
Use quantum run FILE --json for a local result. Use quantum hardware for the offline-first control center or quantum hardware doctor for adapter diagnostics.
```

## archimedes mechanics

```text
Open an analytical mechanical experiment, or print its reproducible run record

Usage: archimedes mechanics [OPTIONS] [EXPERIMENT]

Arguments:
  [EXPERIMENT]  [default: gears] [possible values: lever, pulley, gears, screw, buoyancy, hydraulics, linkage, fourbar, cam, eccentric, beam, robotics, columns, control]

Options:
      --param <NAME=VALUE>  
      --skip-intro          
      --no-animation        
      --steps <STEPS>       [default: 0]
      --theme <THEME>       [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks          Use Unicode half-block images without terminal probing
      --json                JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help                Print help
```

## archimedes simulate

```text
Usage: archimedes simulate [OPTIONS] <MODEL>

Arguments:
  <MODEL>  [possible values: lever]

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes gallery

```text
Usage: archimedes gallery [OPTIONS]

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes archive

```text
Usage: archimedes archive [OPTIONS]

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes legacy

```text
Usage: archimedes legacy [OPTIONS]

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes doctor

```text
Usage: archimedes doctor [OPTIONS]

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

## archimedes config

```text
Usage: archimedes config [OPTIONS]

Options:
      --skip-intro     
      --no-animation   
      --theme <THEME>  [possible values: syracuse, alexandria, blueprint, archive, phosphor]
      --halfblocks     Use Unicode half-block images without terminal probing
      --json           JSON for diagnostics, catalogue search, mechanics and quantum results
  -h, --help           Print help
```

