# bitaligned
A rust no-std libary to work with data on bit level.
# Features
## Bit
A wrapper around a single bit.
## Sized
BitSized is a small trait to define an object's size in bits. For example, u32 takes 32 bits, while bool takes 1 bit.
## Operators
### Bitwise
Bitwise and BitwiseAssign operators include all common bit operations, which are position independend, such as AND, OR, XOR, NAND, NOT and so on.
### Sequencial
SequencialInfo gives read only access on bits, allowing to count ones for example. Sequencial and SequencialAssign include all common position dependend operators, such as Shift or Rotate.
### Index
BitIndex and BitsIndex enables accessing either a single bit, or multiple bits inside of an object.
## Bits
Bits is a struct that includes a bit slice, to work on certain bits inside of an object.
### AsBits
The AsBits trait allows to convert an object into a bits slice.
### BitIterator
A iterator to iterate over a given slice of bits.
