# Standard library
Eel's standard library features common functionality written in native Rust.  
Therefore, functions imported from the standard library are highly performant.  
Imports from the eel standard library are always prefixed with "eel.lib".

## IO module
Imported using prefix: eel.lib.io  
  
The IO module features commonly used IO operations.

#### IO::File
IO::File's constructor takes in one string argument and returns a IO::File object.  
Example:
``` eel
import eel.lib.io.{IO::File};

let f = IO::File("path/to/file");
```

#### IO::File.readLines()
The readLines() method can be called on a IO::File instance.  
It returns a string-array containing the file's contents line by line.  
Example:
``` eel
import eel.lib.io.{IO::File};

let f = IO::File("path/to/file");
let content = f.readLines();
```