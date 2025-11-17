
### rabbitmq

rabbitmqctl 用于服务管理和通用运算符任务
```bash
rabbitmq-plugins enable rabbitmq_management

# exchange declare: 声明一个 exchange
# type=direct: 指定 exchange 类型为 direct（根据需要更改为 topic、fanout 或 headers）
# durable=true: 设置 exchange 为持久化，这样即使 RabbitMQ 重启后仍然存在
rabbitmqadmin declare exchange name=apiServers type=fanout durable=true

rabbitmqadmin declare exchange name=dataServers type=topic durable=true

rabbitmqctl list_exchanges
```


rabbitmq-diagnostics 用于诊断监控和运行状况检查

```bash
rabbitmq-diagnostics ping
rabbitmq-diagnostics status
rabbitmq-diagnostics cluster_status
rabbitmq-diagnostics environment
```
