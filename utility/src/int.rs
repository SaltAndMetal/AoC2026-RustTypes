use crate::*;

//Binary digits
//LSB is outermost
//A number is a list of these
//The empty list is 0
//As is any number of 0s
//Leading 0s are allowed and must be handled by functions handling ints
pub struct B0;
pub struct B1;

pub trait IsZeroT {type Out;}
impl IsZeroT for E {
    type Out = True;
}
impl<N> IsZeroT for Cons<B0, N>
where N: IsZeroT
{
    type Out = IsZero<N>;
}
impl<N> IsZeroT for Cons<B1, N> {
    type Out = False;
}
pub type IsZero<N> = <N as IsZeroT>::Out;

pub trait IncT{type Out;}
impl IncT for E {
    type Out = Cons<B1, E>;
}
impl<X> IncT for Cons<B0, X> {
    type Out = Cons<B1, X>;
}
impl<X> IncT for Cons<B1, X>
where X: IncT
{
    type Out = Cons<B0, Inc<X>>;
}
pub type Inc<X> = <X as IncT>::Out;

pub trait DecT{type Out;}
impl<X> DecT for Cons<B1, X> {
    type Out = Cons<B0, X>;
}
impl<X> DecT for Cons<B0, X>
where X: DecT
{
    type Out = Cons<B1, Dec<X>>;
}
pub type Dec<X> = <X as DecT>::Out;

pub trait AddT<X> {type Out;}
impl<X> AddT<X> for E {
    type Out = X;
}
impl<X> AddT<E> for Cons<B0, X> {
    type Out = Cons<B0, X>;
}
impl<X> AddT<E> for Cons<B1, X> {
    type Out = Cons<B1, X>;
}
impl<X, Y> AddT<Cons<B0, Y>> for Cons<B0, X>
where X: AddT<Y>
{
    type Out = Cons<B0, Add<X, Y>>;
}
impl<X, Y> AddT<Cons<B0, Y>> for Cons<B1, X>
where X: AddT<Y>
{
    type Out = Cons<B1, Add<X, Y>>;
}
impl<X, Y> AddT<Cons<B1, Y>> for Cons<B0, X>
where X: AddT<Y>
{
    type Out = Cons<B1, Add<X, Y>>;
}
impl<X, Y> AddT<Cons<B1, Y>> for Cons<B1, X>
where
    Y: IncT,
    X: AddT<Inc<Y>>
{
    type Out = Cons<B0, Add<X, Inc<Y>>>;
}
pub type Add<X, Y> = <X as AddT<Y>>::Out;

//Negative numbers not supported yet
pub trait SubT<X> {type Out;}
impl<X> SubT<E> for X {
    type Out = X;
}
impl<Y> SubT<Cons<B0, Y>> for E
//This guard makes sure that the rest of Y can subtract from E
//To prevent underflow
where E: SubT<Y>
{
    type Out = E;
}
impl<X, Y> SubT<Cons<B0, Y>> for Cons<B0, X>
where X: SubT<Y>
{
    type Out = Cons<B0, Sub<X, Y>>;
}
impl<X, Y> SubT<Cons<B0, Y>> for Cons<B1, X>
where X: SubT<Y>
{
    type Out = Cons<B1, Sub<X, Y>>;
}
impl<X, Y> SubT<Cons<B1, Y>> for Cons<B0, X>
where Y: IncT,
      X: SubT<Inc<Y>>
{
    type Out = Cons<B1, Sub<X, Inc<Y>>>;
}
impl<X, Y> SubT<Cons<B1, Y>> for Cons<B1, X>
where
    X: SubT<Y>
{
    type Out = Cons<B0, Sub<X, Y>>;
}
pub type Sub<X, Y> = <X as SubT<Y>>::Out;

pub trait MulT<X> {type Out;}
impl<X> MulT<E> for X {
    type Out = Cons<B0, E>;
}
impl<X, Y> MulT<Cons<B0, X>> for Y
where Y: MulT<X>
{
    type Out = Cons<B0, Mul<Y, X>>;
}
impl<X, Y> MulT<Cons<B1, X>> for Y
where
    Y: MulT<X>,
    Y: AddT<Cons<B0, Mul<Y, X>>>,
{
    type Out = Add<Y, Cons<B0, Mul<Y, X>>>;
}
pub type Mul<X, Y> = <X as MulT<Y>>::Out;

//Prepends with 0s or deletes leading digits as necessary to make the binary representation the
//given length
//Preserves numerical value only when X < 2^N, which ensures no leading 1s are deleted
pub trait MakeLengthT<N> {type Out;}
impl<Z, N, X> MakeLengthT<N> for X
where N: IsZeroT<Out = Z>,
      X: MakeLengthHT<N, Z>
{
    type Out = MakeLengthH<N, IsZero<N>, X>;
}
pub type MakeLength<X, N> = <X as MakeLengthT<N>>::Out;

pub trait MakeLengthHT<N, Z> {type Out;}
impl<N, X> MakeLengthHT<N, True> for X {
    type Out = E;
}
impl<D, Z, N> MakeLengthHT<N, False> for E
where N: DecT<Out = D>,
      D: IsZeroT<Out = Z>,
      E: MakeLengthHT<D, Z>
{
    type Out = Cons<B0, MakeLengthH<
        Dec<N>,
        IsZero<Dec<N>>,
        E
    >>;
}
impl<D, Z, N, X, XS> MakeLengthHT<N, False> for Cons<X, XS>
where N: DecT<Out = D>,
      D: IsZeroT<Out = Z>,
      XS: MakeLengthHT<D, Z>

{
    type Out = Cons<X, MakeLengthH<
        Dec<N>,
        IsZero<Dec<N>>,
        XS
    >>;
}
pub type MakeLengthH<N, Z, X> = <X as MakeLengthHT<N, Z>>::Out;

pub type N0    = Cons<B0, E>;
pub type N1    = Cons<B1, E>;
pub type N2    = Cons<B0, Cons<B1, E>>;
pub type N3    = Cons<B1, Cons<B1, E>>;
pub type N4    = Cons<B0, Cons<B0, Cons<B1, E>>>;
pub type N5    = Cons<B1, Cons<B0, Cons<B1, E>>>;
pub type N6    = Cons<B0, Cons<B1, Cons<B1, E>>>;
pub type N7    = Cons<B1, Cons<B1, Cons<B1, E>>>;
pub type N8    = Cons<B0, Cons<B0, Cons<B0, Cons<B1, E>>>>;
pub type N9    = Cons<B1, Cons<B0, Cons<B0, Cons<B1, E>>>>;
pub type N10   = Cons<B0, Cons<B1, Cons<B0, Cons<B1, E>>>>;

pub type N48   = Cons<B0, Cons<B0, Cons<B0, Cons<B0, Cons<B1, Cons<B1, E>>>>>>;
pub type N49   = Cons<B1, Cons<B0, Cons<B0, Cons<B0, Cons<B1, Cons<B1, E>>>>>>;
pub type N50   = Cons<B0, Cons<B1, Cons<B0, Cons<B0, Cons<B1, Cons<B1, E>>>>>>;
pub type N51   = Cons<B1, Cons<B1, Cons<B0, Cons<B0, Cons<B1, Cons<B1, E>>>>>>;
pub type N52   = Cons<B0, Cons<B0, Cons<B1, Cons<B0, Cons<B1, Cons<B1, E>>>>>>;
pub type N53   = Cons<B1, Cons<B0, Cons<B1, Cons<B0, Cons<B1, Cons<B1, E>>>>>>;
pub type N54   = Cons<B0, Cons<B1, Cons<B1, Cons<B0, Cons<B1, Cons<B1, E>>>>>>;
pub type N55   = Cons<B1, Cons<B1, Cons<B1, Cons<B0, Cons<B1, Cons<B1, E>>>>>>;
pub type N56   = Cons<B0, Cons<B0, Cons<B0, Cons<B1, Cons<B1, Cons<B1, E>>>>>>;
pub type N57   = Cons<B1, Cons<B0, Cons<B0, Cons<B1, Cons<B1, Cons<B1, E>>>>>>;

pub type N98   = Cons<B0, Cons<B1, Cons<B0, Cons<B0, Cons<B0, Cons<B1, Cons<B1, E>>>>>>>;

pub type N100  = Cons<B0, Cons<B0, Cons<B1, Cons<B0, Cons<B0, Cons<B1, Cons<B1, E>>>>>>>;

pub type N103  = Cons<B1, Cons<B1, Cons<B1, Cons<B0, Cons<B0, Cons<B1, Cons<B1, E>>>>>>>;

pub type N111  = Cons<B1, Cons<B1, Cons<B1, Cons<B1, Cons<B0, Cons<B1, Cons<B1, E>>>>>>>;

pub type N114  = Cons<B0, Cons<B1, Cons<B0, Cons<B0, Cons<B1, Cons<B1, Cons<B1, E>>>>>>>;

pub type N118  = Cons<B0, Cons<B1, Cons<B1, Cons<B0, Cons<B1, Cons<B1, Cons<B1, E>>>>>>>;

pub type N121  = Cons<B1, Cons<B0, Cons<B0, Cons<B1, Cons<B1, Cons<B1, Cons<B1, E>>>>>>>;
