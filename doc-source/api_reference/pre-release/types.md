# Types
Eel supports a number of different primitive data types.  
You can as well define your custom data types using structs.

### Primitive types
##### int32
<ul>
    <li>32 bit signed integer</li>
    <li>Does not contain anything but numbers ranging from 0 to 9</li>
    <li>ranges from -2,147,483,648 to 2,147,483,647</li>
</ul>

##### string
<ul>
    <li>supports following escape sequences:
        <ul>
            <li>\n => new line</li>
            <li>\t => inserts a tab</li>
            <li>\r => carriage return</li>
            <li>\\ => inserts a '\' character</li>
            <li>\" => inserts a '"' character</li>
            <li>\0 => inserts a null character</li>
        </ul>
    </li>
</ul>