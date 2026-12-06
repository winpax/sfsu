#!/usr/bin/env bash
#MISE alias="b"
#USAGE flag "--target <target>" help="Build for the given target triple" default="host-tuple"
#USAGE flag "--features <features>" help="Build with the given features enabled" default="default"
#USAGE flag "--beta" help="Build with the beta feature enabled" env="BETA_BUILD"
#USAGE flag "--profile <profile>" help="Build in the given profile" default="dev"

FEATURES="${usage_features?:-default}"

if [ "${usage_beta:-false}" = "true" ]; then
	FEATURES="$FEATURES,beta"
fi

cargo b --features "$FEATURES" \
	--target "${usage_target?}" \
	--profile "${usage_profile?}"