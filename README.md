# Chiyo lang

Under development and has almost no functionality

## Syntax:
When importing something, you should have in mind the name for the function in C stdlib
```
import printf

func main(): int {
  let text: str = "America ya!"
  printf(text)

  let x: int = 23
  printf("x is %d", x)

  let y: int = x * 3 - 2
  return y
}
```
It's mandatory to return a value at the end of the function, like in C

Control flow for now supports if/else expressions and while loops, like that:
```
if (condition) {
  // code
} else {
  // code
}

while (condition) {
  // code
}
```

## TODO:
- [x] Compile (poggers)
- [x] Arithmetic expressions
- [x] Variables
- [x] Comparative expressions
- [x] If conditionals
- [x] Else conditionals
- [x] While loop
- [ ] Good error report
- [x] Standard library (partial)
- [x] Support for libc
- [x] Functions
- [x] Scopes and local variables
- [ ] Pointers
- [ ] Arrays
- [ ] For loop
- [ ] Structs
- [ ] Enums
- [ ] Optimizer
- [ ] Rewrite the language using itself

## References
- https://norasandler.com/2017/11/29/Write-a-Compiler.html
- https://craftinginterpreters.com/
- https://github.com/bext-lang/b
- https://pt.wikipedia.org/wiki/Compilador
- https://web.stanford.edu/class/cs107/guide/x86-64.html
- https://chromium.googlesource.com/chromiumos/docs/+/master/constants/syscalls.md
- https://youtube.com/playlist?list=PLUDlas_Zy_qC7c5tCgTMYq2idyyT241qs&si=7aIcu5O_o8uvv8JE
