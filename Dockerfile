FROM golang:1.24-alpine AS build
WORKDIR /src
COPY . .
RUN CGO_ENABLED=0 go build -trimpath -ldflags="-s -w" -o /portfolio .

FROM scratch
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=build /portfolio /portfolio
EXPOSE 8080
VOLUME /data
ENTRYPOINT ["/portfolio", "-inbox", "/data/messages.jsonl"]
