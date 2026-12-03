use crate::*;

pub struct Greater;
pub struct Lesser;
pub struct Equal;

//Outputs True if the two relations supplied are equal
//Outputs False otherwise
pub trait IsRelationT<R> {type Out;}
impl IsRelationT<Equal> for Equal {
    type Out = True;
}
impl IsRelationT<Greater> for Equal {
    type Out = False;
}
impl IsRelationT<Lesser> for Equal {
    type Out = False;
}
impl IsRelationT<Equal> for Greater {
    type Out = False;
}
impl IsRelationT<Greater> for Greater {
    type Out = True;
}
impl IsRelationT<Lesser> for Greater {
    type Out = False;
}
impl IsRelationT<Equal> for Lesser {
    type Out = False;
}
impl IsRelationT<Greater> for Lesser {
    type Out = False;
}
impl IsRelationT<Lesser> for Lesser {
    type Out = True;
}
pub type IsRelation<L, R> = <L as IsRelationT<R>>::Out;

//Outputs L unless L = Equal in which case outputs R
pub trait TieBreakT<R> {type Out;}
impl<R> TieBreakT<R> for Greater {
    type Out = Greater;
}
impl<R> TieBreakT<R> for Lesser {
    type Out = Lesser;
}
impl<R> TieBreakT<R> for Equal {
    type Out = R;
}
pub type TieBreak<L, R> = <L as TieBreakT<R>>::Out;

//For mis-matching lowest bits, get Cmp<L, R> but if equal tie-break with the result
pub trait CmpT<R> {type Out;}
impl CmpT<E> for E {
    type Out = Equal;
}
impl<N> CmpT<E> for Cons<B0, N>
where N: CmpT<E>
{
    type Out = Cmp<N, E>;
}
impl<N> CmpT<Cons<B0, N>> for E
where E: CmpT<N>
{
    type Out = Cmp<E, N>;
}
impl<N> CmpT<E> for Cons<B1, N> {
    type Out = Greater;
}
impl<N> CmpT<Cons<B1, N>> for E {
    type Out = Lesser;
}
impl<L, R> CmpT<Cons<B0, R>> for Cons<B0, L>
where L: CmpT<R>
{
    type Out = Cmp<L, R>;
}
impl<L, R> CmpT<Cons<B1, R>> for Cons<B1, L>
where L:CmpT<R>
{
    type Out = Cmp<L, R>;
}
impl<L, R> CmpT<Cons<B0, R>> for Cons<B1, L>
where L: CmpT<R>,
      Cmp<L, R>: TieBreakT<Greater>
{
    type Out = TieBreak<Cmp<L, R>, Greater>;
}
impl<L, R> CmpT<Cons<B1, R>> for Cons<B0, L>
where L: CmpT<R>,
      Cmp<L, R>: TieBreakT<Lesser>
{
    type Out = TieBreak<Cmp<L, R>, Lesser>;
}
pub type Cmp<L, R> = <L as CmpT<R>>::Out;

//Ties broken to the left
pub trait MaxT<R> {type Out;}
impl<L: CmpT<R>, R> MaxT<R> for L
where <L as CmpT<R>>::Out: IsRelationT<Lesser>,
      <<L as CmpT<R>>::Out as IsRelationT<Lesser>>::Out: IfElseT<R, L>
{
    type Out = IfElse<IsRelation<Cmp<L, R>, Lesser>, R, L>;
}
pub type Max<L, R> = <L as MaxT<R>>::Out;

//Ties broken to the left
pub trait MinT<R> {type Out;}
impl<L: CmpT<R>, R> MinT<R> for L
where <L as CmpT<R>>::Out: IsRelationT<Greater>,
      <<L as CmpT<R>>::Out as IsRelationT<Greater>>::Out: IfElseT<R, L>,
{
    type Out = IfElse<IsRelation<Cmp<L, R>, Greater>, R, L>;
}

pub type Min<L, R> = <L as MinT<R>>::Out;
