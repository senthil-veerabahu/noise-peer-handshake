#!/bin/bash
curl https://sh.rustup.rs -sSf | sh
sudo apt-get update
sudo apt install build-essential
sudo apt-get install protobuf-compiler
sudo apt install -y clang