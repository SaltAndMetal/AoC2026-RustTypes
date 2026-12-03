#![allow(dead_code)]
#![recursion_limit = "32768"]

mod input;
use input::Input;

use utility::*;

trait ColourToNumberT {type Out;}
impl ColourToNumberT for Cr {
    type Out = N0;
}
impl ColourToNumberT for Co {
    type Out = N1;
}
impl ColourToNumberT for Cy {
    type Out = N2;
}
impl ColourToNumberT for Cg {
    type Out = N3;
}
impl ColourToNumberT for Cb {
    type Out = N4;
}
impl ColourToNumberT for Cv {
    type Out = N5;
}
type ColourToNumber<X> = <X as ColourToNumberT>::Out;

trait ColourStrToNumbersT {type Out;}
impl ColourStrToNumbersT for Cons<CEndLine, E> {
    type Out = E;
}
impl<C, CS> ColourStrToNumbersT for Cons<C, CS>
where C: ColourToNumberT,
      CS: ColourStrToNumbersT
{
    type Out = Cons<ColourToNumber<C>, ColourStrToNumbers<CS>>;
}
type ColourStrToNumbers<X> = <X as ColourStrToNumbersT>::Out;

trait PartOneSolutionT {type Out;}
impl<NS> PartOneSolutionT for NS
where NS: PartOneSolutionHT<N0, N0>
{
    type Out = PartOneSolutionH<N0, N0, NS>;
}
type PartOneSolution<NS> = <NS as PartOneSolutionT>::Out;

//C and P are current colour (as integer) and position
trait PartOneSolutionHT<C, P> {type Out;}
impl<C, P> PartOneSolutionHT<C, P> for E {
    type Out = P;
}
impl<B, ZOr6, ZOr6N, ZOr6NC, ZOr6NCP, C, P, N, NS> PartOneSolutionHT<C, P> for Cons<N, NS>
where N: CmpT<C>,
      Cmp<N, C>: IsRelationT<Greater, Out = B>,
      B: IfElseT<N0, N6, Out = ZOr6>,
      N: AddT<ZOr6, Out = ZOr6N>,
      ZOr6N: SubT<C, Out = ZOr6NC>,
      P: AddT<ZOr6NC, Out = ZOr6NCP>,
      NS: PartOneSolutionHT<N, ZOr6NCP>
      
{
    type Out = PartOneSolutionH<
        N,
        Add<P,
            Sub<
                Add<N,
                    IfElse<
                        IsRelation<Cmp<N, C>, Greater>,
                        N0,
                        N6
                    >
                >,
            C>
        >,
        NS
    >;
}
type PartOneSolutionH<C, P, NS> = <NS as PartOneSolutionHT<C, P>>::Out;

trait MinNonZeroNumOrSixT {type Out;}
impl<ZNS, Small, NS> MinNonZeroNumOrSixT for NS
where NS: RemoveT<N0, Out = ZNS>,
      ZNS: ExtremeT<Lesser, Out = Small>,
      Small: UnwrapOrT<N6>
{
    type Out = UnwrapOr<Extreme<Remove<N0, NS>, Lesser>, N6>;
}
type MinNonZeroNumOrSix<NS> = <NS as MinNonZeroNumOrSixT>::Out;


trait PartTwoSolutionT {type Out;}
impl<MNS, SLNS, LSNSMNS, NS> PartTwoSolutionT for NS
where NS: MinNonZeroNumOrSixT<Out = MNS>,
      NS: LenT,
      N6: MulT<Len<NS>, Out = SLNS>,
      SLNS: AddT<MNS, Out = LSNSMNS>,
      LSNSMNS: SubT<N6>
{
    type Out =
        Sub<
            Add<
                Mul<N6, Len<NS>>,
                MinNonZeroNumOrSix<NS>
        >,
        N6
    >;
}
type PartTwoSolution<NS> = <NS as PartTwoSolutionT>::Out;

trait RunT {type Out;}
impl<I, NS> RunT for I
where I: ColourStrToNumbersT<Out = NS>,
      NS: PartOneSolutionT
        + PartTwoSolutionT
{
    type Out = Product<
        PartOneSolution<NS>,
        PartTwoSolution<NS>
        >;
}
type Run<I> = <I as RunT>::Out;

fn show() -> Run<Input> {}

fn main() {}
