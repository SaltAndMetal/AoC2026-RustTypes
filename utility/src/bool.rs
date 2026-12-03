pub struct True;
pub struct False;

//Returns A if P is True else returns B
//Both branches are eagerly evaluated
pub trait IfElseT<A, B> {type Out;}
impl<A, B> IfElseT<A, B> for True {
    type Out = A;
}
impl<A, B> IfElseT<A, B> for False {
    type Out = B;
}

pub type IfElse<P, A, B> = <P as IfElseT<A, B>>::Out;

pub trait OrT<R> {type Out;}
impl OrT<True> for True {
    type Out = True;
}
impl OrT<True> for False {
    type Out = True;
}
impl OrT<False> for True {
    type Out = True;
}
impl OrT<False> for False {
    type Out = False;
}
pub type Or<L, R> = <L as OrT<R>>::Out;

pub trait NotT {type Out;}
impl NotT for True {
    type Out = False;
}
impl NotT for False {
    type Out = True;
}
pub type Not<X> = <X as NotT>::Out;
