# Chiyo lang

Under development and has almost no functionality

## Syntax:
When defining variables you must define its type

```
let text: str = "America ya!"
dst->print(text)

let x: int = 23
let y: int = 23 * 3 - 2
dst->exit(y)
```

Control flow for now supports if expressions and while loops, like that:
```
if (condition) {
  // code
}

while (condition) {
  // code
}
```

## TODO:
[x] Compile
[x] Arithmetic expressions
[x] Variables
[x] Comparative expressions
[x] If conditionals
[ ] Else conditionals
[ ] Good error report
[x] Standard library (partial)
[ ] Support for libc
[ ] Functions
[ ] Scopes and local variables
[ ] Pointers
[ ] Arrays
[ ] Structs
[ ] Enums
[ ] Optimizer
[ ] Self hosting
