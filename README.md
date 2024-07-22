# Noise Peer Handshake



## Getting started

Clone the repository by running the below command

```text
cd $HOME
mkdir -p test-noise-hanshake
cd test-noise-hanshake
git clone https://gitlab.com/coderodent/noise-peer-handshake.git
cd $HOME/test-noise-hanshake/noise-peer-handshake
```

### Install Rust
For building the project requires rust, PROTOC, CLANG, CC. The below command installs all of them. 

```shell
bash set-up-rust.sh
```

If you already have rust installed, you can run the below command to install build essentials
```shell
sudo apt-get update
sudo apt install build-essential
```


If you already have rust installed, you can run the below command to install protobuf compiler
```shell
sudo apt-get install protobuf-compiler
```

If you already have rust installed, you can run the below command to install clang
```shell
sudo apt install -y clang
```
### Run Substrate node

To clone substrate node template, run the below command
```shell
bash clone-substrate-note.sh
```

To build substrate node template, run the below command. This command takes about 15 mins to complete
```shell
bash build-substrate.sh
```

To run substrate node template, run the below command. 
```shell
bash run-substrate.sh
```

Make sure 30333 port is opened in firewall for incoming connections

### Run Client

To clone the client code,
```shell
bash clone-noise-handshake.sh
```p


To run the client
```shell
cd $HOME/tests-noise-hanshake/noise-peer-handshake/
cargo run -- HOST_OFSUBSTRATE:PORT
```

PORT is usually 30333

If bothe substrate and client are running on same node

```shell
cargo run -- 127.0.0.1:30333
```

The code will try to send hello message after the handshake is successful. 
The output of the above command looks like

```text
2024-07-22T10:30:43.564445Z  INFO polkadot_peer: connecting to host  13.233.172.135:30333
2024-07-22T10:30:43.603490Z DEBUG multistream_select::dialer_select: Dialer: Proposed protocol: /noise    
2024-07-22T10:30:43.642827Z TRACE multistream_select::protocol: Received message: Header(V1)    
2024-07-22T10:30:43.642924Z TRACE multistream_select::protocol: Received message: Protocol(Protocol("/noise"))    
2024-07-22T10:30:43.642963Z DEBUG multistream_select::dialer_select: Dialer: Received confirmation for protocol: /noise    
2024-07-22T10:30:43.645440Z  INFO lib_noise_peer::handshake: initializing Symmetric state with remote...
2024-07-22T10:30:43.645505Z  INFO lib_noise_peer::handshake: writing local ephermral key...
2024-07-22T10:30:43.646292Z DEBUG lib_noise_peer::noiseio: try writing noise frame data length... 
2024-07-22T10:30:43.646338Z DEBUG lib_noise_peer::noiseio: successfully written noise frame metadata(length 2)
2024-07-22T10:30:43.646355Z DEBUG lib_noise_peer::noiseio: try writing noiseframe data... 
2024-07-22T10:30:43.646372Z DEBUG lib_noise_peer::noiseio: succesfully writter noise frame  data of length 32
2024-07-22T10:30:43.646412Z  INFO lib_noise_peer::noiseio: reading  noise frame  data length...
2024-07-22T10:30:43.646434Z TRACE lib_noise_peer::noiseio: waiting to read  noise frame data length...
2024-07-22T10:30:43.764106Z  INFO lib_noise_peer::noiseio: reading  noise frame  data length...
2024-07-22T10:30:43.764197Z  INFO lib_noise_peer::noiseio: read bytes of length 2
2024-07-22T10:30:43.764256Z  INFO lib_noise_peer::noiseio: reading  noise frame  data ...
2024-07-22T10:30:43.764292Z  INFO lib_noise_peer::noiseio: read bytes of length 200
2024-07-22T10:30:43.764327Z  INFO lib_noise_peer::handshake: reading remote ephemeral key...
2024-07-22T10:30:43.764377Z  INFO lib_noise_peer::handshake: performing ee dh operation...
2024-07-22T10:30:43.765369Z  INFO lib_noise_peer::handshake: reading remote static key...
2024-07-22T10:30:43.765413Z  INFO lib_noise_peer::handshake: performing es dh operation...
2024-07-22T10:30:43.766137Z  INFO lib_noise_peer::handshake: reading remote identity...
2024-07-22T10:30:43.766227Z DEBUG lib_noise_peer::handshake: Remote Identity Public key PublicKey { publickey: Ed25519(PublicKey(compressed): 8a9b7dbefcab7bfa79d89ca4a081f0c0c762e5c455e1b9d01e5d28ef6c4) }
2024-07-22T10:30:43.766259Z  INFO lib_noise_peer::handshake: Verifying remote identity 
2024-07-22T10:30:43.778069Z  INFO lib_noise_peer::handshake: remote identity verfied succcessfully
2024-07-22T10:30:43.778087Z  INFO lib_noise_peer::handshake: writing local static key...
2024-07-22T10:30:43.778117Z  INFO lib_noise_peer::handshake: performing se dh operation...
2024-07-22T10:30:43.778617Z  INFO lib_noise_peer::handshake: writing local identity
2024-07-22T10:30:43.778653Z DEBUG lib_noise_peer::noiseio: try writing noise frame data length... 
2024-07-22T10:30:43.778688Z DEBUG lib_noise_peer::noiseio: successfully written noise frame metadata(length 2)
2024-07-22T10:30:43.778699Z DEBUG lib_noise_peer::noiseio: try writing noiseframe data... 
2024-07-22T10:30:43.778712Z DEBUG lib_noise_peer::noiseio: succesfully writter noise frame  data of length 1176
2024-07-22T10:30:43.778725Z  INFO lib_noise_peer::handshake: local identity sent to peer succesfully
2024-07-22T10:30:43.778737Z TRACE polkadot_peer: ===============================
2024-07-22T10:30:43.778746Z TRACE polkadot_peer: Handshake succesfully completed
2024-07-22T10:30:43.778758Z TRACE polkadot_peer: ===============================
2024-07-22T10:30:43.778803Z TRACE polkadot_peer: trying to send hello to polkadot peer
2024-07-22T10:30:43.778820Z DEBUG lib_noise_peer::noiseio: try writing noise frame data length... 
2024-07-22T10:30:43.779037Z DEBUG lib_noise_peer::noiseio: successfully written noise frame metadata(length 2)
2024-07-22T10:30:43.779058Z DEBUG lib_noise_peer::noiseio: try writing noiseframe data... 
2024-07-22T10:30:43.779072Z DEBUG lib_noise_peer::noiseio: succesfully writter noise frame  data of length 21
2024-07-22T10:30:43.779102Z  INFO lib_noise_peer::noiseio: reading  noise frame  data length...
2024-07-22T10:30:43.779119Z TRACE lib_noise_peer::noiseio: waiting to read  noise frame data length...
2024-07-22T10:30:43.896927Z  INFO lib_noise_peer::noiseio: reading  noise frame  data length...
2024-07-22T10:30:43.897020Z ERROR lib_noise_peer::noiseio: Error while reading noise frame data length Connection reset by peer (os error 54)

```

The below output confirms that the handshake is successful
```text
2024-07-22T10:30:43.778737Z TRACE polkadot_peer: ===============================
2024-07-22T10:30:43.778746Z TRACE polkadot_peer: Handshake succesfully completed
2024-07-22T10:30:43.778758Z TRACE polkadot_peer: ===============================

```


Sending hello message fail with the below error

```text
2024-07-22T10:30:43.897020Z ERROR lib_noise_peer::noiseio: Error while reading noise frame data length Connection reset by peer (os error 54)
```