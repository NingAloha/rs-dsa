struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

struct List<T> {
    head: Option<Box<Node<T>>>,
    length: usize,
}

impl<T> List<T> {
    fn new() -> Self {
        Self {
            head: None,
            length: 0,
        }
    }

    fn push_front(&mut self, value: T) {
        let new_heed = Node {
            value,
            next: self.head.take(),
        };
        self.head = Some(Box::new(new_heed));
        self.length += 1;
    }

    fn length(&self) -> usize {
        self.length
    }

    fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    fn pop_front(&mut self) -> Option<T> {
        let node = self.head.take();
        if let Some(node) = node {
            self.head = node.next;
            self.length -= 1;
            return Some(node.value);
        }
        None
    }
}
