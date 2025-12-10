# Getting Started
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
``` eel
fn main: int32(args: string[]) {
    let number = 5;
    let plus = "+";
    println(number);
    println(plus);
    println(number);
    println(f"= {number + number}");
    ret 0;
}
```

```
Output:
5
+
5
= 10
```
As you can see, you can assign a value to a variable using the <i>let</i> keyword.  
You can print any variable to the console using println(). 
   
In the last line before the return statement, you can see a so-called <i>f-string</i>.  
This <i>f-string</i> interpolates expressions you write in between curly braces into the printed string.  
That way, it is also possible to do calculation not just while assigning the result to a variable,  
but also to interpolate the result into a string.