use crate::*;

//Characters
pub struct CZero;
pub struct COne;
pub struct CTwo;
pub struct CThree;
pub struct CFour;
pub struct CFive;
pub struct CSix;
pub struct CSeven;
pub struct CEight;
pub struct CNine;
pub struct CEndLine;

pub struct CR;
pub struct CO;
pub struct CY;
pub struct CG;
pub struct CB;
pub struct CV;

//Converts a single character to an integer
pub trait CharToIntT {type Out;}
impl CharToIntT for CZero {
    type Out = BZero;
}
impl CharToIntT for COne {
    type Out = BOne;
}
impl CharToIntT for CTwo {
    type Out = BTwo;
}
impl CharToIntT for CThree {
    type Out = BThree;
}
impl CharToIntT for CFour {
    type Out = BFour;
}
impl CharToIntT for CFive {
    type Out = BFive;
}
impl CharToIntT for CSix {
    type Out = BSix;
}
impl CharToIntT for CSeven {
    type Out = BSeven;
}
impl CharToIntT for CEight {
    type Out = BEight;
}
impl CharToIntT for CNine {
    type Out = BNine;
}
pub type CharToInt<X> = <X as CharToIntT>::Out;

//Converts a 3-char string of digits to an integer
//Base 10
pub trait StrToInt3 {type Out;}
impl<IA, IB, IC, TIB, TIBIC, HIA, A, B, C> StrToInt3 for Cons<A, Cons<B, Cons<C, E>>>
where A: CharToIntT<Out = IA>,
      B: CharToIntT<Out = IB>,
      C: CharToIntT<Out = IC>,
      IB: MulT<BTen, Out = TIB>,
      TIB: AddT<IC, Out = TIBIC>,
      IA: MulT<BHundred, Out = HIA>,
      HIA: AddT<TIBIC>

{
    type Out = Add<
        Mul<CharToInt<A>, BHundred>,
        Add<Mul<CharToInt<B>, BTen>,
        CharToInt<C>>
    >;
}

