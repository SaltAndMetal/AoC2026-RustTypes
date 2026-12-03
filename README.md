# Solutions to Advent of Code 2026, done entirely in the Rust type system.
## Fundamentals
The rust type system is Turing complete. It writes as a functional, dynamically typed, Haskell-like language.
Opaque values can be instantiated with ```struct V```, and recursive values with ```struct R<X>(PhantomData<X>)``` (PhantomData prevents the compiler from complaining about an unused type variable).
As there are no meta-types, all values essentially have the same type. Thus, the recursive values can hold anything, and it is up to the constructor to supply the right type of thing.
To create functions, we use traits. To illustrate, here is a simple implementation of the Peano integers, with an increment function.
```
struct Zero;
struct Succ<N>(PhantomData<N>);

trait IncT {type Out}
impl IncT for Zero {
    type Out = Succ<Zero>;
}
impl IncT for Succ<N> {
    type Out = Succ<Inc<N>>;
}
type Inc<N> = <N as IncT>::Out;
```
We can branch via pattern matching at a function boundary, and loop via recursion. This is enough for turing-completeness, and not only that, but a programming language that is only partly mind-exploding to work in. It's not a pleasant programming experience, but it's closer to haskell than brainfuck.
One fun property of this language is that the opaque and recursive values are all you get. There are no numbers, booleans, collection types, strings, or any other types of literals. This means that we have to build everything that we want.

## I/O
In order to read the input from a file, we need to make it a type. To do this, I use a macro (LLM-written, as writing macros to read files is not the focus of this project) which reads the input file, and then converts it to a type. To avoid sneaking any extra processing into this macro, the type is a simple String, implemented via linked list, with each character as an opaque constant. This type ends up being comically large, as it recurses to a depth equal to the number of characters in the input file. For more on this, see the section about Compiler Limits.

Our final value is going to end up being a type, and to execute the program, we run the compiler. To avoid ever having to run an actual rust binary, I use a type mismatch compilation error to output the type. By writing
```
fn show() -> Run<Input> {}
```
The compiler complains that the actual output of ```show``` is the unit type, where it expected ```Run<Input>```. The type ```Run<Input>``` is the output of our computation, and so we read the output off the compiler's complaint.

## Compiler Limits
It is important to increase the usual limits on the compiler to avoid it running out of resources. So far, this has involved passing the environmental variable ```RUST_MIN_STACK=100000000```, and annotating ```#![recursion_limit = "32768"]``` at the top of ```main.rs```. The limits of the compiler also limit how you can do your computation. For example, the Peano numbers I use above, effectively a unary system, are completely impractical for large numbers. As the solution to day 1 already contains 9 digits, binary representations of numbers are essential. Additionally, as this type language is not a RAM machine, it is impossible to implement a vector, and large storage needs to happen in a binary tree, not a linked list, for similar reasons. So far, I've managed to do OK with input strings in a simple linked list, which works for a day 1 file of around 10,000 input characters, but if there are ever files an order of magnitude longer, it will also become necessary to store the strings in a binary tree.

While writing, I had to make sure not to let the huge input type touch the files I was working in, or it would crash rust-analyzer, only importing it in at the end.

## Errors
The errors given for any non-trivial bug are very unhelpful. Often, if you make a logic error the compiler will just run out of memory, or never halt, or exhibit some other strange behaviour. For this reason, I use an LLM to do static analysis and meta-type checking. I recommend you do similar if you also try this or a similar project.
