use crate::*;

//Characters are just UTF-8 numbers
//Numbers not guaranteed to be any specific length if leading zeros

//Characters
pub type C0 = N48;
pub type C1 = N49;
pub type C2 = N50;
pub type C3 = N51;
pub type C4 = N52;
pub type C5 = N53;
pub type C6 = N54;
pub type C7 = N55;
pub type C8 = N56;
pub type C9 = N57;
pub type CEndLine = N10;

pub type Cr = N114;
pub type Co = N111;
pub type Cy = N121;
pub type Cg = N103;
pub type Cb = N98;
pub type Cv = N118;

//Converts a single character to an integer
//Gives nonsense answers on non-digit characters
pub trait CharToIntT {type Out;}
impl<X> CharToIntT for X
where X: SubT<C0>
{
    type Out = Sub<X, C0>;
}
pub type CharToInt<X> = <X as CharToIntT>::Out;

//Converts a 3-char string of digits to an integer
//Base 10
pub trait StrToInt3 {type Out;}
impl<IA, IB, IC, TIB, TIBIC, HIA, A, B, C> StrToInt3 for Cons<A, Cons<B, Cons<C, E>>>
where A: CharToIntT<Out = IA>,
      B: CharToIntT<Out = IB>,
      C: CharToIntT<Out = IC>,
      IB: MulT<N10, Out = TIB>,
      TIB: AddT<IC, Out = TIBIC>,
      IA: MulT<N100, Out = HIA>,
      HIA: AddT<TIBIC>

{
    type Out = Add<
        Mul<CharToInt<A>, N100>,
        Add<Mul<CharToInt<B>, N10>,
        CharToInt<C>>
    >;
}

