# Noise Peer Handshake

The lib-noise-peer library tries to emulate https://docs.rs/libp2p-noise/latest/libp2p_noise/ to perform noise handshake after tcp connection is established. 
The library currently only support XX handshake pattern(both parties have static key and exchange their static public keys). 
The library is tested by connecting to polkadot's substrate node running on 30333 port.  

### Install Rust
For building the project requires rust, PROTOC, CLANG, CC. The below command installs all of them. 

```shell
curl https://sh.rustup.rs -sSf | sh
sudo apt-get update
sudo apt install build-essential
sudo apt-get install protobuf-compiler
sudo apt install -y clang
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

To clone substrate node template, run the below commands
```shell
cd $HOME
mkdir -p test-noise-hanshake
cd test-noise-hanshake
git clone https://github.com/substrate-developer-hub/substrate-node-template.git
cd substrate-node-template
```

To build substrate node template, run the below command. This command takes about 15 mins to complete
```shell
. ~/.bashrc 
cd $HOME/test-noise-hanshake/substrate-node-template
cargo build --release
```

To run substrate node template, run the below command. 
```shell
cd $HOME/test-noise-hanshake/substrate-node-template
./target/release/node-template --dev
```

Make sure 30333 port is opened in firewall for incoming connections

### Run Client

To clone the client code,
```shell
mkdir -p $HOME/test-noise-hanshake
cd $HOME/test-noise-hanshake
git clone https://gitlab.com/coderodent/noise-peer-handshake.git
cd noise-peer-handshake/polkadot-peer/
```


To run the client
```shell
cd $HOME/test-noise-hanshake/noise-peer-handshake/
cargo run -- HOST_OF_SUB_STRATE:PORT
```

PORT is usually 30333

If bothe substrate and client are running on same node

```shell
cargo run -- 127.0.0.1:30333
```

The code will try to send hello message after the handshake is successful. 
The output of the above command looks like

```text
2024-07-23T10:22:04.700565Z  INFO polkadot_peer: host is ["/Users/senthilveerabahu_1/codebase/noise-peer-handshake/target/debug/polkadot-peer", "127.0.0.1:30333"]
2024-07-23T10:22:04.700653Z  INFO polkadot_peer: connecting to host  127.0.0.1:30333
2024-07-23T10:22:04.701560Z DEBUG multistream_select::dialer_select: Dialer: Proposed protocol: /noise    
2024-07-23T10:22:04.701768Z TRACE multistream_select::protocol: Received message: Header(V1)    
2024-07-23T10:22:04.701801Z TRACE multistream_select::protocol: Received message: Protocol(Protocol("/noise"))    
2024-07-23T10:22:04.701817Z DEBUG multistream_select::dialer_select: Dialer: Received confirmation for protocol: /noise    
2024-07-23T10:22:04.703289Z  INFO lib_noise_peer::handshake: initializing Symmetric state with remote...
2024-07-23T10:22:04.703509Z  INFO initiator::: lib_noise_peer::handshake: writing local ephermral key...
2024-07-23T10:22:04.704106Z TRACE initiator::: lib_noise_peer::handshake: writing to io data of length 32
2024-07-23T10:22:04.704138Z TRACE initiator::: lib_noise_peer::handshake: write to io [194, 148, 36, 203, 213, 246, 162, 37, 145, 178, 164, 168, 85, 85, 171, 2, 240, 92, 136, 134, 230, 32, 185, 93, 146, 33, 116, 78, 220, 178, 234, 127]
2024-07-23T10:22:04.704179Z DEBUG initiator::: lib_noise_peer::noiseio: try writing noise frame data length... 
2024-07-23T10:22:04.704248Z DEBUG initiator::: lib_noise_peer::noiseio: successfully written noise frame metadata(length 2)
2024-07-23T10:22:04.704268Z DEBUG initiator::: lib_noise_peer::noiseio: try writing noiseframe data... 
2024-07-23T10:22:04.704289Z DEBUG initiator::: lib_noise_peer::noiseio: succesfully writter noise frame  data of length 32
2024-07-23T10:22:04.704343Z  INFO initiator::: lib_noise_peer::noiseio: reading  noise frame  data length...
2024-07-23T10:22:04.704375Z TRACE initiator::: lib_noise_peer::noiseio: waiting to read  noise frame data length...
2024-07-23T10:22:04.704670Z  INFO initiator::: lib_noise_peer::noiseio: reading  noise frame  data length...
2024-07-23T10:22:04.704706Z  INFO initiator::: lib_noise_peer::noiseio: read bytes of length 2
2024-07-23T10:22:04.705240Z  INFO initiator::: lib_noise_peer::noiseio: reading  noise frame  data ...
2024-07-23T10:22:04.705277Z  INFO initiator::: lib_noise_peer::noiseio: read bytes of length 200
2024-07-23T10:22:04.705304Z  INFO initiator::: lib_noise_peer::handshake: reading remote ephemeral key...
2024-07-23T10:22:04.705332Z  INFO initiator::: lib_noise_peer::handshake: performing ee dh operation...
2024-07-23T10:22:04.705856Z  INFO initiator::: lib_noise_peer::handshake: reading remote static key...
2024-07-23T10:22:04.705878Z TRACE initiator::: lib_noise_peer::handshake: decrypt using hash [252, 91, 231, 178, 172, 34, 165, 111, 122, 140, 136, 62, 173, 231, 254, 130, 121, 112, 171, 116, 133, 32, 204, 190, 79, 253, 202, 66, 171, 139, 85, 11]
2024-07-23T10:22:04.706635Z  INFO initiator::: lib_noise_peer::handshake: performing initiator es dh operation...
2024-07-23T10:22:04.707193Z  INFO initiator::: lib_noise_peer::handshake: reading remote identity...
2024-07-23T10:22:04.707227Z TRACE initiator::: lib_noise_peer::handshake: decrypt using hash [106, 189, 175, 89, 209, 176, 162, 35, 74, 82, 158, 163, 240, 166, 117, 110, 130, 192, 56, 254, 188, 137, 190, 198, 88, 249, 160, 71, 25, 158, 122, 95]
2024-07-23T10:22:04.707303Z DEBUG initiator::: lib_noise_peer::handshake: Remote Identity Public key PublicKey { publickey: Ed25519(PublicKey(compressed): c44096f69e2278fe5e9b64277921f92b51a53aed551ed5d11c94668149a18e) }
2024-07-23T10:22:04.707336Z  INFO initiator::: lib_noise_peer::handshake: Verifying remote identity 
2024-07-23T10:22:04.718659Z  INFO initiator::: lib_noise_peer::handshake: remote identity verfied succcessfully
2024-07-23T10:22:04.718710Z  INFO initiator::: lib_noise_peer::handshake: writing local static key...
2024-07-23T10:22:04.718740Z TRACE initiator::: lib_noise_peer::handshake: encrypt using hash [28, 242, 34, 153, 4, 162, 245, 211, 184, 102, 82, 101, 86, 52, 82, 212, 94, 248, 118, 200, 79, 225, 103, 17, 244, 36, 107, 94, 241, 199, 226, 120]
2024-07-23T10:22:04.718775Z  INFO initiator::: lib_noise_peer::handshake: performing se dh operation...
2024-07-23T10:22:04.719260Z  INFO initiator::: lib_noise_peer::handshake: writing local identity
2024-07-23T10:22:04.719307Z TRACE initiator::: lib_noise_peer::handshake: encrypt using hash [114, 202, 66, 107, 97, 29, 83, 254, 34, 66, 180, 229, 239, 221, 6, 1, 214, 80, 65, 22, 210, 6, 243, 192, 128, 49, 64, 199, 11, 62, 253, 71]
2024-07-23T10:22:04.719337Z TRACE initiator::: lib_noise_peer::handshake: writing to io data of length 168
2024-07-23T10:22:04.719352Z TRACE initiator::: lib_noise_peer::handshake: write to io [141, 29, 55, 254, 54, 158, 166, 183, 99, 33, 197, 226, 167, 194, 165, 64, 49, 47, 62, 9, 87, 221, 240, 189, 92, 205, 13, 20, 78, 194, 175, 9, 7, 204, 184, 43, 204, 255, 77, 152, 174, 120, 201, 79, 228, 188, 158, 190, 245, 60, 204, 167, 54, 55, 66, 171, 177, 127, 153, 26, 31, 187, 26, 213, 205, 186, 236, 36, 151, 41, 162, 24, 96, 233, 252, 139, 187, 149, 65, 34, 178, 58, 72, 231, 196, 9, 101, 96, 128, 156, 189, 199, 103, 68, 245, 173, 83, 199, 66, 174, 98, 221, 170, 114, 106, 91, 31, 241, 87, 129, 21, 51, 156, 16, 253, 254, 143, 206, 166, 251, 24, 70, 231, 59, 197, 66, 74, 211, 121, 239, 132, 192, 121, 19, 101, 131, 235, 246, 168, 46, 195, 6, 143, 154, 201, 188, 146, 193, 181, 103, 47, 145, 76, 18, 59, 145, 241, 251, 52, 212, 80, 82, 213, 172, 125, 194, 120, 58]
2024-07-23T10:22:04.719613Z DEBUG initiator::: lib_noise_peer::noiseio: try writing noise frame data length... 
2024-07-23T10:22:04.719667Z DEBUG initiator::: lib_noise_peer::noiseio: successfully written noise frame metadata(length 2)
2024-07-23T10:22:04.719685Z DEBUG initiator::: lib_noise_peer::noiseio: try writing noiseframe data... 
2024-07-23T10:22:04.720719Z DEBUG initiator::: lib_noise_peer::noiseio: succesfully writter noise frame  data of length 168
2024-07-23T10:22:04.720750Z  INFO initiator::: lib_noise_peer::handshake: local identity sent to peer successfully
2024-07-23T10:22:04.720794Z DEBUG polkadot_peer: ===============================
2024-07-23T10:22:04.720806Z DEBUG polkadot_peer: Handshake succesfully completed
2024-07-23T10:22:04.720815Z DEBUG polkadot_peer: ===============================
2024-07-23T10:22:04.720850Z TRACE polkadot_peer: trying to send hello to polkadot peer
2024-07-23T10:22:04.720863Z DEBUG lib_noise_peer::noiseio: try writing noise frame data length... 
2024-07-23T10:22:04.721497Z DEBUG lib_noise_peer::noiseio: successfully written noise frame metadata(length 2)
2024-07-23T10:22:04.721513Z DEBUG lib_noise_peer::noiseio: try writing noiseframe data... 
2024-07-23T10:22:04.721526Z DEBUG lib_noise_peer::noiseio: succesfully writter noise frame  data of length 21
2024-07-23T10:22:04.721544Z  INFO lib_noise_peer::noiseio: reading  noise frame  data length...
2024-07-23T10:22:04.721562Z TRACE lib_noise_peer::noiseio: waiting to read  noise frame data length...
```

The below output confirms that the handshake is successful
```text
2024-07-22T10:30:43.778737Z TRACE polkadot_peer: ===============================
2024-07-22T10:30:43.778746Z TRACE polkadot_peer: Handshake succesfully completed
2024-07-22T10:30:43.778758Z TRACE polkadot_peer: ===============================

```


After successful handshake, "hello" string is sent to peer and no reponse is received

```text
2024-07-23T10:22:04.720850Z TRACE polkadot_peer: trying to send hello to polkadot peer
2024-07-23T10:22:04.720863Z DEBUG lib_noise_peer::noiseio: try writing noise frame data length... 
2024-07-23T10:22:04.721497Z DEBUG lib_noise_peer::noiseio: successfully written noise frame metadata(length 2)
2024-07-23T10:22:04.721513Z DEBUG lib_noise_peer::noiseio: try writing noiseframe data... 
2024-07-23T10:22:04.721526Z DEBUG lib_noise_peer::noiseio: succesfully writter noise frame  data of length 21
2024-07-23T10:22:04.721544Z  INFO lib_noise_peer::noiseio: reading  noise frame  data length...
2024-07-23T10:22:04.721562Z TRACE lib_noise_peer::noiseio: waiting to read  noise frame data length...
```


### Test

**Refer to lib-noise-peer/tests/mod.rs**

The test uses tokio duplexstream to create connection between initiator and responder and performs the handshake. 
Once the handshake is successful, it uses the two generated cipher states to encrypt and decrypt messages 