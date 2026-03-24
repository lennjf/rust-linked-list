use std::fmt::Debug;



type Link<T> = Option<Box<Node<T>>>;

pub struct List<T:Debug> {
    head: Link<T>,
}

struct Node<T> {
    elem: T,
    next: Link<T>
}

pub struct IntoIter<T: Debug> (List<T>);

pub struct Iter<'a, T: Debug> {
    next: Option<&'a Node<T>>,
}

pub struct IterMut<'a, T: Debug> {
    next: Option<&'a mut Node<T>>,
}


impl<T:Debug> List<T> {
    pub fn new() -> Self {
        List {
            head: None
        }
    }

    pub fn push(&mut self, elem: T) {
        let new_node = Box::new(Node{
            elem: elem,
            next: self.head.take(),
        });

        self.head = Some(new_node);
    }

    pub fn push_back(&mut self, elem: T) {
        let mut cur = &mut self.head;
        while let Some(node) = cur {
            cur = &mut node.next;
        }
        *cur = Some(Box::new(Node { elem, next: None }))
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node|{
            self.head = node.next;
            node.elem
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node|{
            &node.elem
        })  
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node|{
            &mut node.elem
        })  
    }

    pub fn into_iter(self) -> IntoIter<T> {
        IntoIter(self)
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref()
        }
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            next: self.head.as_deref_mut()
        }
    }
}

impl<T:Debug> Drop for List<T> {
    fn drop(&mut self) {
        let mut link = self.head.take();
        while let Some(mut boxed_node) = link {
            println!("droped one ele, {:?}", boxed_node.elem);
            link = boxed_node.next.take();
        }
    }
}

impl<T:Debug> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop()
    }
}

impl<'a, T:Debug> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.take().map(|node|{
            self.next = node.next.as_deref();
            &node.elem
        })  
    }
}

impl<'a, T:Debug> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.take().map(|node|{
            self.next = node.next.as_deref_mut();
            &mut node.elem
        })  
    }
}

#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn basics() {
        let mut list = List::new();
        assert_eq!(list.pop(), None);
        list.push(1);
        list.push(2);
        list.push(3);
        list.push_back(4);
        list.push_back(5);
        list.push_back(6);
        assert_eq!(list.peek(), Some(&3));
        let p = list.peek_mut();
        p.map(|e|*e = 9);
        assert_eq!(list.pop(), Some(9));
        assert_eq!(list.pop(), Some(2));
        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.pop(), Some(4));
        assert_eq!(list.pop(), Some(5));
        assert_eq!(list.pop(), Some(6));
        assert_eq!(list.pop(), None);

    }

    #[test]
    fn iter() {
        let mut list = List::new();
        list.push(1);
        list.push(2);
        list.push(3);

        let mut iter = list.iter();
        assert_eq!(iter.next(), Some(&3));
        assert_eq!(iter.next(), Some(&2));
        assert_eq!(iter.next(), Some(&1));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn into_iter() {
        let mut list = List::new();
        list.push(1);
        list.push(2);
        list.push(3);

        let mut iter = list.into_iter();
        assert_eq!(iter.next(), Some(3));
        assert_eq!(iter.next(), Some(2));
        assert_eq!(iter.next(), Some(1));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn iter_mut() {
        let mut list = List::new();
        list.push(1);
        list.push(2);
        list.push(3);

        let iter_mut = list.iter_mut();
        for i in iter_mut {
            *i = *i + 1;
        }

        let mut iter = list.iter();
        assert_eq!(iter.next(), Some(&4));
        assert_eq!(iter.next(), Some(&3));
        assert_eq!(iter.next(), Some(&2));
        assert_eq!(iter.next(), None);
    }

}
