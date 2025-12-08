# Eel CLI
The Eel CLI is responsible of running eel files and handling command line arguments for both the runtime as well as the eel program.  
  
To run an Eel program, execute:
``` bash
    eel [Runtime arguments] <program_file>.eel [Eel program arguments]
```

If no arguments are provided whatsoever, not even a program file, the help text will be printed.  
  
If an unknown argument is provided, an error message will be printed.  
  
If a program file does not exist or cannot be opened, an error message will be printed.

### Currently supported runtime arguments
<table>
    <tr>
        <th>Argument</th>
        <th>Function</th>
    </tr>
    <tr>
        <td>-h / --help</td>
        <td>Displays a help text</td>
    </tr>
    <tr>
        <td>-v / --version</td>
        <td>Displays the eel version</td>
    </tr>
</table>
