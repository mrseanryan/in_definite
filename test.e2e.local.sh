#!/bin/bash
set -e
echo "Testing local package..."
./go.sh umbrella
test "$(./go.sh shoes | tail -n 1)" = "shoes"
test "$(./go.sh "French Fries" | tail -n 1)" = "French Fries"
echo "Test [done]"
