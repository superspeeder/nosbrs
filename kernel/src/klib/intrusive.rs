use core::pin::Pin;
use core::ptr::NonNull;

pub struct IntrusiveLinkedList<T: IntrusiveLinkedListNode> {
    head: Option<NonNull<T>>,
    tail: Option<NonNull<T>>,

}

pub trait IntrusiveLinkedListNode {
    fn next(&self) -> Option<NonNull<Self>>;
    fn prev(&self) -> Option<NonNull<Self>>;
}
