///Buffer that maintains the current position of the read/write pointer.
pub struct NoiseBuffer<T> {
    buffer: Vec<T>,
    index: usize,
}


impl<T: Copy + Default> NoiseBuffer<T> {
    pub fn len(&self) -> usize {
        self.buffer.len()
    }
    //Empties the buffer and set the index to 0
    pub fn clear(&mut self) {
        self.buffer.clear();
        self.index = 0;
    }

    //Replaces the buffer with given content and reset the index to 0. This is used during noise read operation from underlying io
    pub fn replace(&mut self, buffer: Vec<T>) {
        self.buffer.clear();
        self.buffer = buffer;
        self.index = 0;
    }

    //Initialized buffer
    pub fn new() -> Self {
        NoiseBuffer::<T> {
            buffer: vec![],
            index: 0,
        }
    }

    //Reads the next length bytes from buffer and returns it as slice. Index is moved to the new length position
    pub fn read_next(&mut self, length: usize) -> &[T] {
        self.ensure_additional_capacity(length);
        let result = &self.buffer[self.index..self.index + length];
        self.index = self.index + length;
        result
    }

    //writes `data` into buffer. The method expands the buffer if required and copied `data` into current buffer
    pub fn write_next(&mut self, data: &[T]) {
        self.ensure_additional_capacity(data.len());
        self.buffer[self.index..data.len()].copy_from_slice(data);
        self.index = self.index + data.len();
    }

    //ensures additional capacityin the buffer. rust copy_slice operation requires both source and target to be of same length and this method tries to achieve that.
    fn ensure_additional_capacity(&mut self, additional_capacity: usize) {
        if (self.buffer.len() < self.index + additional_capacity) {
            self.buffer.resize(self.index + additional_capacity, T::default());
        }
    }

    //Gets the next n data from buffer where n is the length of data requested. This is used during read operation. Index is not incremented
    pub fn get_next_slice(&mut self, length: usize) -> &[T] {
        self.ensure_additional_capacity(length);
        &self.buffer[self.index..self.index + length]
    }

    //Gets rest of the data as immutable slice
    pub fn get_rest_slice(&mut self) -> &[T] {
        &self.buffer[self.index..]
    }

    //Gets rest of the data as mutable slice. It ensure that the slice returned is at least as big as length. This is used during write operation
    pub fn get_rest_mut_slice(&mut self, length: usize) -> &mut [T] {
        self.ensure_additional_capacity(length);
        &mut self.buffer[self.index..]
    }

    //Trims the buffer to index+length size
    pub fn trim_to_length_from_index(&mut self, length: usize) {
        self.buffer.truncate(self.index + length);
    }

    //increments the buffer index to index+length
    pub fn increment_index(&mut self, length: usize) {
        self.index = self.index + length;
    }

    pub fn get_filled_data_as_slice(&self) -> &[T] {
        &self.buffer[..self.index]
    }
}

#[test]
fn test_buffer_write_next() {
    let mut buffer = NoiseBuffer::new();

    assert_eq!(0, buffer.len());

    let data = b"hello";
    buffer.write_next(data);
    assert_eq!(buffer.index, data.len());
}

#[test]
fn test_buffer_clear() {
    let mut buffer = NoiseBuffer::<u8>::new();
    let data = b"hello";
    buffer.write_next(data);
    buffer.clear();
    assert_eq!(buffer.index, 0);
    assert_eq!(0, buffer.len());
}

#[test]
fn test_additional_capacity() {
    let mut buffer = NoiseBuffer::<u8>::new();
    let data = b"hello";
    buffer.write_next(data);
    buffer.ensure_additional_capacity(100);
    assert_eq!(buffer.len(), 100 + data.len());
    assert_eq!(data.len(), buffer.index);

}

#[test]
fn test_get_rest_mut_slice() {
    let mut buffer = NoiseBuffer::<u8>::new();
    let data = b"hello";
    buffer.write_next(data);

    let slice = buffer.get_rest_mut_slice(1000);
    assert_eq!(slice.len(), 1000);
    assert_eq!(data.len(), buffer.index);
}
#[test]
fn test_buffer_trim_to_length() {
    let mut buffer = NoiseBuffer::<u8>::new();
    let data = b"hello";
    buffer.write_next(data);
    buffer.ensure_additional_capacity(100);

    buffer.trim_to_length_from_index(10);
    assert_eq!(data.len() + 10, buffer.len());
}

#[test]
fn test_buffer_get_filled_data_as_slice() {
    let mut buffer = NoiseBuffer::<u8>::new();
    let data = b"hello";
    buffer.write_next(data);
    buffer.ensure_additional_capacity(100);


    let result = buffer.get_filled_data_as_slice();
    assert_eq!(result.len(), data.len());
}

#[test]
fn test_buffer_increment_index(){
    let mut buffer = NoiseBuffer::<u8>::new();
    let data = b"hello";
    buffer.write_next(data);
    buffer.increment_index(100);
    assert_eq!(data.len() + 100, buffer.index);
}

#[test]
fn test_read_buffer() {
    let data = b"hello";
    let mut buffer = NoiseBuffer {
        buffer: data.to_vec(),
        index: 0,
    };
    assert_eq!(data.len(), buffer.len());

    let slice = buffer.get_next_slice(2);
    assert_eq!(slice.len(), 2);
    assert_eq!(String::from_utf8(slice.to_vec()).unwrap(), "he");
    buffer.increment_index(2);


    let slice = buffer.get_rest_slice();
    assert_eq!(slice.len(), 3);
    assert_eq!(String::from_utf8(slice.to_vec()).unwrap(), "llo");


}