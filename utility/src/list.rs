use crate::*;

//List;
pub struct E;
pub struct Cons<X, XS>(PhantomData<X>, PhantomData<XS>);

pub trait LenT {type Out;}
impl LenT for E {
    type Out = BZero;
}
impl<X, XS> LenT for Cons<X, XS>
where XS: LenT,
      Len<XS>: IncT
{
    type Out = Inc<Len<XS>>;
}
pub type Len<X> = <X as LenT>::Out;

//Set C to Lesser for Min and Greater for Max
//Ties broken towards earliest element
pub trait ExtremeT<C> {type Out;}
impl<C> ExtremeT<C> for E {
    type Out = Nothing;
}
impl<X, C> ExtremeT<C> for Cons<X, E> {
    type Out = Just<X>;
}

impl<Best, Rel, Pick, X, Y, YS, C> ExtremeT<C>
    for Cons<X, Cons<Y, YS>>
where
    Cons<Y, YS>: ExtremeT<C, Out = Just<Best>>,
    Best: CmpT<X, Out = Rel>,
    Rel: IsRelationT<C, Out = Pick>,
    Pick: IfElseT<Best, X>,
{
    type Out = Just<IfElse<Pick, Best, X>>;
}
pub type Extreme<X, C> = <X as ExtremeT<C>>::Out;
