#
# libevl r63 (EVL ABI 48). xenomai-images only carries r62 as a fixed
# release, so this mirrors its libevl_62.bb, using the debian/ files from
# that layer.
#
# SPDX-License-Identifier: MIT
#

require recipes-xenomai/libevl/libevl.inc

FILESEXTRAPATHS:prepend := "${LAYERDIR_xenomai}/recipes-xenomai/libevl/files:"

SRC_URI += "git://gitlab.com/Xenomai/xenomai4/libevl.git;protocol=https;branch=master;tag=r${PV}"
