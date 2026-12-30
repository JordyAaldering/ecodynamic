use std::{
    fs,
    io::{self, BufRead, BufReader, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    sync::Arc,
    thread,
};

use ecodynamic_api::*;

pub struct Client {
    stream: UnixStream,
    reader: BufReader<UnixStream>,
    properties: Properties,
}

impl Client {
    pub fn accept(stream: UnixStream) -> io::Result<Self> {
        let mut reader = BufReader::new(stream.try_clone()?);
        let properties: Properties = read_json(&mut reader)?;
        if properties.max_threads == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "client max_threads must be greater than zero",
            ));
        }
        log::debug!("Client accepted: {properties:?}");

        Ok(Self {
            stream,
            reader,
            properties,
        })
    }

    pub fn properties(&self) -> &Properties {
        &self.properties
    }

    pub fn read(&mut self) -> io::Result<Option<ClientMessage>> {
        read_line(&mut self.reader)?
            .map(|line| {
                let message = serde_json::from_str(&line).map_err(|error: serde_json::Error| {
                    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
                })?;
                log::trace!("Received: {message:?}");
                Ok(message)
            })
            .transpose()
    }

    pub fn write(&mut self, message: &impl serde::Serialize) -> io::Result<()> {
        write(&mut self.stream, message)
    }
}

pub fn serve<H>(listener: UnixListener, once: bool, handler: H) -> io::Result<()>
where
    H: Fn(UnixStream) -> io::Result<()> + Send + Sync + 'static,
{
    if once {
        let stream = listener
            .incoming()
            .next()
            .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "listener closed"))??;
        return handler(stream);
    }

    let handler = Arc::new(handler);
    for stream in listener.incoming() {
        let stream = stream?;
        let handler = Arc::clone(&handler);
        thread::spawn(move || {
            if let Err(error) = handler(stream) {
                log::error!("Client error: {error}");
            }
        });
    }
    Ok(())
}

pub fn open() -> io::Result<UnixListener> {
    if fs::metadata(LETTERBOX_PATH).is_ok() {
        log::warn!("Closing previous socket: {LETTERBOX_PATH}");
        fs::remove_file(LETTERBOX_PATH)?;
    }
    log::debug!("Creating socket: {LETTERBOX_PATH}");
    let listener = UnixListener::bind(LETTERBOX_PATH)?;
    fs::set_permissions(LETTERBOX_PATH, fs::Permissions::from_mode(0o666))?;
    Ok(listener)
}

pub fn close() -> io::Result<()> {
    log::debug!("Closing socket: {LETTERBOX_PATH}");
    fs::remove_file(LETTERBOX_PATH)
}

pub fn accept(stream: UnixStream) -> io::Result<Client> {
    Client::accept(stream)
}

fn read_json<T: serde::de::DeserializeOwned>(rdr: &mut impl BufRead) -> io::Result<T> {
    let mut line = String::new();
    rdr.read_line(&mut line)?;
    serde_json::from_str(line.trim_end()).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Invalid JSON capabilities: {error}"),
        )
    })
}

fn read_line(rdr: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut line = String::new();
    let bytes_read = rdr.read_line(&mut line)?;
    if bytes_read == 0 {
        log::debug!("Client disconnected");
        Ok(None)
    } else {
        Ok(Some(line))
    }
}

pub fn write<T: serde::Serialize + ?Sized>(stream: &mut UnixStream, message: &T) -> io::Result<()> {
    serde_json::to_writer(&mut *stream, message).map_err(io::Error::other)?;
    stream.write_all(b"\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_message(json: &str) -> ClientMessage {
        let (mut client, server) = UnixStream::pair().unwrap();
        writeln!(client, "{json}").unwrap();
        serde_json::from_str(&read_line(&mut BufReader::new(server)).unwrap().unwrap()).unwrap()
    }

    #[test]
    fn request_variants_are_optional() {
        let ClientMessage::Request(request) = read_message(r#"{"task_id":1,"variants":[7,42]}"#)
        else {
            panic!("expected a request");
        };
        assert_eq!(request.variants, [7, 42]);

        let ClientMessage::Request(request) = read_message(r#"{"task_id":1}"#) else {
            panic!("expected a request");
        };
        assert!(request.variants.is_empty());
    }

    #[test]
    fn sample_is_not_mistaken_for_request() {
        assert_eq!(
            match read_message(r#"{"task_id":1,"energy":2.0,"runtime":3.0}"#) {
                ClientMessage::Sample(sample) => sample.task_id,
                ClientMessage::Request(_) => panic!("expected a sample"),
            },
            1
        );
    }

    #[test]
    fn client_messages_preserve_the_wire_format() {
        let request = ClientMessage::Request(Request {
            task_id: 1,
            variants: vec![7, 42],
            problem_size: None,
        });
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"task_id":1,"variants":[7,42]}"#
        );

        let sample = ClientMessage::Sample(Sample {
            task_id: 1,
            energy: 2.5,
            runtime: 3.0,
            usertime: None,
        });
        assert_eq!(
            serde_json::to_string(&sample).unwrap(),
            r#"{"task_id":1,"energy":2.5,"runtime":3.0}"#
        );
    }
}
