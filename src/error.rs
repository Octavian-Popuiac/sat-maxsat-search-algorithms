use std::io;

pub fn invalido(mensagem: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, mensagem.into())
}
