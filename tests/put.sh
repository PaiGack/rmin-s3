#!/bin/bash

curl -v 127.0.0.1:20001/objects/test -XPUT -d"this is a test object"
