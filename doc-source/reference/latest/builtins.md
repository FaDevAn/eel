# Builtin functions
Eel supports a number of builtin functions and methods.  

## functions
- println
- print
- type
- abs
- len

#### println
The println() function takes a string as an argument and prints it to the console.  
If a non-string argument is given, it will try to convert it.  
If a struct type (custom type) is given, it will use the string converter if possible.  
A newline will be put in after printing out.

#### print
The println() function takes a string as an argument and prints it to the console.  
If a non-string argument is given, it will try to convert it.  
If a struct type (custom type) is given, it will use the string converter if possible.  
No newline will be put in after printing out.

#### type
The type() function takes one argument of any type and returns the type of that argument as a string.

#### abs
The abs() function takes a number as an argument and returns its absolute value.

#### len
The len() function takes either a string or an array as an argument as returns its length.

## methods
### string methods
- substring
- toCharArray

#### substring
The string.substring method takes either one or two integer arguments.  
If one argument is given, it returns the substring from position "argument" to the end.  
If two arguments are given, it returns the substring from position "argument 1" to "argument 2".

#### toCharArray
The string.toCharArray() method returns the string as a char array.


### char array methods
- toString()

#### toString
The char_array.toString() method returns the given char array as string.