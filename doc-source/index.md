# Getting Started

## About Eel
Eel is an open source and easy to learn dynamically typed programming language emphasizing rapid development and readability.  
To get started please look at the "Getting Started" section.
You can find Eel on GitHub: [Eel language](https://github.com/FaDevAn/eel)

## Installation
#### Windows
To install Eel on a Windows system, download the latest release from GitHub for Windows.  
Extract the zip file to any folder you want and add this folder to the PATH variable.

#### Linux
To install Eel on a Windows system, download the latest release from GitHub for Linux.  
Extract the tar file to any folder you want and link the eel binary to /usr/local/bin.

#### Build it yourself
To build Eel yourself, clone the repository, cd into it and run <i>cargo build --release</i>.

## Writing your first Eel program
To create an Eel program, create a file and give it the extension .eel.  
In this file, write:
``` eel
fn main: int32(args: string[]) {
    ret 0;
}
```

What you just typed is the most minimal possible Eel program.  
This program does nothing except returning 0 as a sign of successful execution.  
Using the <i>fn</i> keyword, you can define a function.  
  
Next follows the function's identifier, in this case <i>main</i>.  
Then follows a colon and the return type of the function.  
  
Between the parentheses you find the function's parameter list.  
A parameter is made up from an identifier (in this case "args"), a colon and a data type.  
To add more paramaters, seperate them with a comma.  
  
Then, the area between the curly braces is called the function's body.  
In the body, you will find a list of statements that the function will execute.  
In this case, the function will just return 0 using the <i>ret</i> keyword.  
  
Keep in mind that a function will terminate once it reaches a <i>ret</i> statement.  
  
To print out something to the console, call the <i>println()</i> function above the return statement. For example:  
``` eel
println("Hello, World!");
```

This will print <i>Hello, World!</i> to the console.

## Working with variables
In Eel, there are different types of variables.  
To see all the different primitive types, please look at the <a href="reference/latest/types.html">Types page</a>
To define variables, use the following syntax:
``` eel
let <name> = <value>;
```
or optionally for readability:
``` eel
let <name>: <type> = <value>;
```

If you do not provide a type, Eel will guess the type depending on the value.  
Using the 2nd option, please note that the value will <i>not</i> be casted to the given type.  
For example defining following:
``` eel
let number: int128 = 15;
```
will result in <i>number</i> being an int32.  
To convert it to an int128, use:
``` eel
let number: int128 = int128(15);
```

## Working with functions
You have already seen how to define a function.  
Using the same pattern, you can define functions other than <i>main</i> yourself:
``` eel
fn foo: void() {
    // do something
}
```
and then call it using
``` eel
foo();
```

## Working with structs
To define custom data types, you can use <i>structs</i>.  
For example, you could define a <i>Point</i> using the following:
``` eel
struct Point {
    data:
        x: float32 -> (get, set) // member variable implementing getters and setters
        y: float32 -> (get, set) // member variable implementing getters and setters

    functions:
        export default Point(x: float32, y: float32) // Constructor that automatically maps given parameters to the member variables

        export Point() { // Creating a 2nd constructor
            this.x = 0.0;
            this.y = 0.0;
        }

        export fn compare: bool(other: Point) { // function returning true if a given Point matches this Point
            ret this.x == other.x && this.y == other.y;
        }

    operations:
        export operation "+" (other: Point) { // Overloading the "+" operation to work with two Point objects
            ret Point(this.x + other.x, this.y + other.y);
        }

    converters:
        export converter string() { // Converting Point to string representation
            ret f"[Point: x = {this.x}, y = {this.y}]";
        }
}
```
Call it using the following:
``` eel
fn main: int32(args: string[]) {
    let p1 = Point(3.0, 4.0); // calling the default constructor
    let p2 = Point(); // calling the 2nd constructor

    let p3 = p1 + p2; // using the overloaded "+" operation

    let matches = p1.compare(p3); // using the compare function

    println(p1);
    println(p2);
    println(p3);
    println(f"p1 matches p3: {matches}");
    
    p1.y = 10.0; // using the setter for y
    println(f"p1's y value: {p1.y}"); // using the getter for y
    ret 0;
}
```
Output:
```
[Point: x = 3.0, y = 4.0]
[Point: x = 0.0, y = 0.0]
[Point: x = 3.0, y = 4.0]
p1 matches p3: true
p1's y value: 10.0
```

Please note that the four sections (data, functions, operations and converters)  
are optional and can be left out if not needed.

## Working across multiple .eel files
As you may have noticed, in the struct above, the keyword <i>export</i> is used.  
This keyword makes functions, variables and structs available from the outside.  
For example, if the 2nd constructor would not have been exported, it would not have been able to be called  
in the main function.  
Furthermore, the export keyword also enables variables, funcitons and structs to be used in other .eel files.  
  
Let's say we have following file structure:

```
src
|- main.eel
|- lib
   |- math.eel
```

main.eel:
``` eel
import lib.math.*; // imports everything from math library
import lib.math.{pi, add}; // imports specific things from math library
import lib.math.pi; // imports only pi from math library


fn main: int32(args: string[]) {
    println(f"Value of pi is: {pi}");
    println(f"Sum of 5 and 10 is: {add(5, 10)}");
    println(Point(2.0, 10.0));
    ret 0;
}
```

lib/math.eel:
``` eel
export let pi = 3.14159;

export fn add: int32(a: int32, b: int32) {
    ret a + b;
}


export struct Point {
    data:
        x: float32 -> (get, set)
        y: float32 -> (get, set)

    functions:
        export default Point(x: float32, y: float32)

        export Point() {
            this.x = 0.0;
            this.y = 0.0;
        }

        export fn compare: bool(other: Point) {
            ret this.x == other.x && this.y == other.y;
        }

    operations:
        export operation "+" (other: Point) {
            ret Point(this.x + other.x, this.y + other.y);
        }

    converters:
        export converter string() {
            ret f"[Point: x = {this.x}, y = {this.y}]";
        }
}
```

Output:
```
Value of pi is: 3.14159
Sum of 5 and 10 is: 15
[Point: x = 2.0, y = 10.0]
```
Trying to import non-exported variables, functions or structs result in a error.

## Working with namespaces
To further structure your .eel files, you can sue namespaces.  
Let's restructure the example from the last section:  
  
lib/math.eel:
``` eel
namespace constants {
    export let pi = 3.14159;
}

namespace math {
    export fn add: int32(a: int32, b: int32) {
        ret a + b;
    }


    export struct Point {
        data:
            x: float32 -> (get, set)
            y: float32 -> (get, set)

        functions:
            export default Point(x: float32, y: float32)

            export Point() {
                this.x = 0.0;
                this.y = 0.0;
            }

            export fn compare: bool(other: Point) {
                ret this.x == other.x && this.y == other.y;
            }

        operations:
            export operation "+" (other: Point) {
                ret Point(this.x + other.x, this.y + other.y);
            }

        converters:
            export converter string() {
                ret f"[Point: x = {this.x}, y = {this.y}]";
            }
    }
}
```

main.eel:
``` eel
import lib.math.{
    constants::pi,
    math::add,
    math::Point
};


fn main: int32(args: string[]) {
    println(f"Value of pi is: {constants::pi}");
    println(f"Sum of 5 and 10 is: {math::add(5, 10)}");
    println(math::Point(2.0, 10.0));
    ret 0;
}
```

Output:
```
Value of pi is: 3.14159
Sum of 5 and 10 is: 15
[Point: x = 2.0, y = 10.0]
```
As you can see, it is now necessary to import and namespaced variables, functions and structs using their namespace,  
followed by a double colon.  
This results in more structured files, also allowing (in this case) main.eel to define pi, add and Point itself  
without conflicting with the imported ones.

## End of Getting started
This is the end of the Getting Started section.  
For further information please refer to the <a href="reference/latest.html">Reference pages</a>.