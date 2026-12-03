use crate::*;

//List;
pub struct E;
pub struct Cons<X, XS>(PhantomData<X>, PhantomData<XS>);

pub trait LenT {type Out;}
impl LenT for E {
    type Out = N0;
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

//Only works on types which implement Cmp 
pub trait RemoveT<X> {type Out;}
impl<X> RemoveT<X> for E {
    type Out = E;
}
impl<XCN, B, X, N, NS> RemoveT<X> for Cons<N, NS>
    where X: CmpT<N, Out = XCN>,
          XCN: IsRelationT<Equal, Out = B>,
          Cons<N, NS>: RemoveHT<X, B>
          
{
    type Out = RemoveH<X, IsRelation<Cmp<X, N>, Equal>, Cons<N, NS>>;
}
pub type Remove<X, NS> = <NS as RemoveT<X>>::Out;

pub trait RemoveHT<X, B> {type Out;}
impl<X, B> RemoveHT<X, B> for E {
    type Out = E;
}
impl<X, N, NS> RemoveHT<X, True> for Cons<N, NS>
where NS: RemoveT<X>
{
    type Out = Remove<X, NS>;
}
impl<X, N, NS> RemoveHT<X, False> for Cons<N, NS>
where NS: RemoveT<X>
{
    type Out = Cons<N, Remove<X, NS>>;
}
pub type RemoveH<X, B, NS> = <NS as RemoveHT<X, B>>::Out;
