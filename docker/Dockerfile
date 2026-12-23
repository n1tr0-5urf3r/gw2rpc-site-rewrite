# The website. Build from the root of the repository:
#   docker build -f docker/Dockerfile -t gw2rpc-site .
FROM nginxinc/nginx-unprivileged:1.29-alpine
LABEL org.opencontainers.image.source=https://github.com/n1tr0-5urf3r/gw2rpc-site-rewrite
COPY docker/nginx.conf /etc/nginx/conf.d/default.conf
COPY site /usr/share/nginx/html
