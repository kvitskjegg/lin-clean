#!/usr/bin/env bash
set -euo pipefail

NAME="lin-clean"
VERSION="0.2.0"
TOPDIR="${HOME}/rpmbuild"
WORKDIR="$(pwd)"

mkdir -p "${TOPDIR}/SOURCES" "${TOPDIR}/SPECS"
rm -rf "/tmp/${NAME}-${VERSION}"
mkdir -p "/tmp/${NAME}-${VERSION}"
cp -a . /tmp/${NAME}-${VERSION}/
rm -f /tmp/${NAME}-${VERSION}/${NAME}-${VERSION}.tar.gz

tar -C /tmp -czf "${TOPDIR}/SOURCES/${NAME}-${VERSION}.tar.gz" "${NAME}-${VERSION}"
cp "${NAME}.spec" "${TOPDIR}/SPECS/"

rpmbuild -ba "${TOPDIR}/SPECS/${NAME}.spec"

echo "Built RPMs are under ${TOPDIR}/RPMS and ${TOPDIR}/SRPMS"
