default: run

run: build
	./main

build:
	cargo run main.chy
	nasm -f elf64 -g main.asm -o main.o
	gcc -lc -o main main.o -no-pie

clean:
	rm -rf main main.o main.asm runtime.o
